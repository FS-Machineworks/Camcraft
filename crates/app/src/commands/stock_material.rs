//! SetStockMaterial (#2015): state the workpiece material of the active
//! setup's stock - and seed it: every operation of that setup takes its
//! tool's seeds for the material now in force there (the feed of a row
//! naming it, the row's stepdown / stepover; `cutting_rows`), all in one
//! undo step. `None` clears it, and the document's material speaks for
//! the setup again. #8143: the running rpm / feed of each tool whose
//! operations then share another material follow it, in the same step
//! (`cutting_rows::running_with`); a tool whose operations run in
//! materials that pick different rows keeps its numbers, and the post
//! refuses it by name (`shared_tool_rows`).
//!
//! Provenance: our own command; the shape follows `SetStockSourceOnly`
//! (resolve the stock at construction, snapshot, pure world writes in
//! apply/invert) and `SetWorkMaterial`'s composite of op edits.

use flecs_ecs::prelude::World;

use crate::commands::{ChangeTool, Command, CommandError, EditOperationParams};
use crate::cutting_rows;
use crate::model;
use crate::setup;
use crate::stock_material;
use crate::tools::WorkMaterial;

pub struct SetStockMaterial {
    /// The stock entity, resolved from the active setup at construction.
    stock_name: String,
    prev: Option<WorkMaterial>,
    next: Option<WorkMaterial>,
    tools: Vec<ChangeTool>,
    ops: Vec<EditOperationParams>,
}

impl SetStockMaterial {
    /// Refused by name when the active setup has no stock yet, or the
    /// stock already states `next`.
    pub fn new(world: &World, next: Option<WorkMaterial>) -> Result<Self, CommandError> {
        let active = setup::active(world);
        let stock_name = setup::stock_entity_name(world, active.as_deref());
        let entity = model::find_by_name(world, &stock_name)
            .filter(|e| model::is_stock(world, e))
            .ok_or_else(|| CommandError::Invalid(format!("no stock '{stock_name}' - set the stock first")))?;
        let prev = stock_material::of_entity(world, &entity);
        if prev == next {
            return Err(CommandError::Invalid(format!("'{stock_name}' already states that workpiece material")));
        }
        let document = crate::cutting::material_of(world);
        let material = next.or(document);
        let here = setup::effective(world, active.as_deref());
        // #8143: the material in force on each setup after the edit.
        let after = |s: Option<&str>| if setup::effective(world, s) == here { material } else { stock_material::in_force(world, s) };
        let now = |s: Option<&str>| stock_material::in_force(world, s);
        let mut tools = Vec::new();
        for (name, e) in model::named_entities(world) {
            let Some(tool) = model::tool_of(world, &e) else { continue };
            let (was, will) = (
                cutting_rows::running_with(world, &name, document, &now),
                cutting_rows::running_with(world, &name, document, &after),
            );
            if was.material != will.material
                && let Some(seeded) = cutting_rows::seeded_for(&tool, will.material)
            {
                tools.push(ChangeTool::seeding(world, &name, seeded)?);
            }
        }
        let mut ops = Vec::new();
        for (name, e) in model::named_entities(world) {
            let Some(op) = model::operation_of(world, &e) else { continue };
            if setup::effective(world, op.setup.as_deref()) != here {
                continue;
            }
            let Some(tool) = model::find_by_name(world, &op.tool).and_then(|t| model::tool_of(world, &t)) else {
                continue;
            };
            if let Some(params) = cutting_rows::reseeded_params(&op.params, &tool, material) {
                ops.push(EditOperationParams::new(world, &name, params)?);
            }
        }
        Ok(Self { stock_name, prev, next, tools, ops })
    }

    /// How many operations the material's rows re-seeded.
    #[must_use]
    pub fn seeded(&self) -> usize {
        self.ops.len()
    }

    /// How many tools took the row's running rpm / feed (#8143).
    #[must_use]
    pub fn seeded_tools(&self) -> usize {
        self.tools.len()
    }

    /// The stock entity the material was stated on.
    #[must_use]
    pub fn stock_name(&self) -> &str {
        &self.stock_name
    }
}

impl Command for SetStockMaterial {
    fn apply(&self, world: &World) {
        stock_material::land(world, &self.stock_name, self.next);
        for t in &self.tools {
            t.apply(world);
        }
        for o in &self.ops {
            o.apply(world);
        }
    }

    fn invert(&self, world: &World) {
        for o in self.ops.iter().rev() {
            o.invert(world);
        }
        for t in self.tools.iter().rev() {
            t.invert(world);
        }
        stock_material::land(world, &self.stock_name, self.prev);
    }
}
