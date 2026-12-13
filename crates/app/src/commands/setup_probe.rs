//! `SetSetupProbeWorkOffset` (#6645): toggle a setup's "Probe work offset"
//! step. Enabling creates a `Probe` operation as the first operation of that
//! setup with `set_wcs` matching the setup's work offset; disabling removes it.
//! Both directions are a single undoable command.

use flecs_ecs::core::EntityViewGet;
use flecs_ecs::prelude::World;

use crate::commands::operation::{CreateOperation, DeleteOperation};
use crate::commands::{Command, CommandError};
use crate::model;
use crate::operation::{Height, OpParams, SrcRef};
use crate::probing::{ProbeDir, ProbeMode};
use crate::schema::{Operation, OperationMeta};
use crate::setup;
use crate::tools::ToolKind;

enum Action {
    Add {
        create: Box<CreateOperation>,
        setup_name: String,
        op_name: String,
        prev_positions: Vec<(String, Option<u32>)>,
    },
    Remove {
        delete: Box<DeleteOperation>,
    },
}

/// Add or remove a setup's leading Probe work-offset operation in one undo step.
pub struct SetSetupProbeWorkOffset {
    setup: String,
    action: Action,
}

impl std::fmt::Debug for SetSetupProbeWorkOffset {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SetSetupProbeWorkOffset")
            .field("setup", &self.setup)
            .finish_non_exhaustive()
    }
}

fn find_setup_probe(world: &World, setup_name: &str) -> Option<String> {
    setup::operation_order(world).into_iter().find_map(|(name, e)| {
        model::operation_of(world, &e)
            .filter(|op| {
                setup::belongs(world, op.setup.as_deref(), setup_name)
                    && matches!(op.params, OpParams::Probe { set_wcs: Some(_), .. })
            })
            .map(|_| name)
    })
}

fn first_probe_tool(world: &World) -> Option<String> {
    model::named_entities(world).into_iter().find_map(|(name, e)| {
        model::tool_of(world, &e)
            .filter(|t| t.kind == ToolKind::Probe)
            .map(|_| name)
    })
}

fn next_probe_name(world: &World) -> String {
    (1..100_000)
        .map(|n| format!("ProbeWCS{n}"))
        .find(|n| model::name_is_free(world, n))
        .unwrap_or_else(|| "ProbeWCS".to_owned())
}

impl SetSetupProbeWorkOffset {
    pub fn new(world: &World, setup_ctx: Option<&str>, enabled: bool) -> Result<Self, CommandError> {
        let setup_name = setup::effective(world, setup_ctx)
            .ok_or_else(|| CommandError::Invalid("no setup in document".to_owned()))?;
        let existing = find_setup_probe(world, &setup_name);
        if enabled {
            if let Some(op) = existing {
                return Err(CommandError::Invalid(format!(
                    "setup '{setup_name}' already has a work-offset probe operation ('{op}')"
                )));
            }
            let tool = first_probe_tool(world).ok_or_else(|| {
                CommandError::Invalid("no probe tool in library - add a probe tool first".to_owned())
            })?;
            let op_name = next_probe_name(world);
            let slot = setup::work_offset(world, &setup_name).unwrap_or(0);
            let params = OpParams::Probe {
                clearance_z: Height::fixed(10.0),
                mode: ProbeMode::Face,
                dir: ProbeDir::ZNeg,
                dir_y: ProbeDir::YPos,
                target: [0.0, 0.0, 0.0],
                radius: 10.0,
                approach: 5.0,
                overtravel: crate::operation::probe_op::default_overtravel(0.5),
                backoff: 1.0,
                fast_feed: 300.0,
                slow_feed: 30.0,
                depth: 3.0,
                inset: 5.0,
                set_wcs: Some(slot as u8),
                tolerance: 0.5,
            };
            let create = Box::new(CreateOperation::new(world, &op_name, &tool, SrcRef::Stock, params)?);
            let prev_positions = setup::operation_order(world)
                .into_iter()
                .filter_map(|(name, e)| {
                    let op = model::operation_of(world, &e)?;
                    let order = e.entity_view(world).try_get::<&OperationMeta>(|m| m.order).flatten();
                    setup::belongs(world, op.setup.as_deref(), &setup_name)
                        .then_some((name, order))
                })
                .collect();
            Ok(Self {
                setup: setup_name.clone(),
                action: Action::Add { create, setup_name, op_name, prev_positions },
            })
        } else {
            let op = existing.ok_or_else(|| {
                CommandError::Invalid(format!(
                    "setup '{setup_name}' has no work-offset probe operation"
                ))
            })?;
            let delete = Box::new(DeleteOperation::new(world, &op)?);
            Ok(Self {
                setup: setup_name,
                action: Action::Remove { delete },
            })
        }
    }

    /// Whether `setup_ctx` currently has a work-offset probe operation.
    #[must_use]
    pub fn is_enabled(world: &World, setup_ctx: Option<&str>) -> bool {
        setup::effective(world, setup_ctx)
            .and_then(|s| find_setup_probe(world, &s))
            .is_some()
    }
}

fn set_op_setup_and_pos(world: &World, name: &str, setup_name: Option<&str>, pos: Option<u32>) {
    use flecs_ecs::core::EntityViewGet;
    let Some(e) = model::find_by_name(world, name) else {
        return;
    };
    if let Some(s) = setup_name
        && let Some(mut op) = model::operation_of(world, &e)
    {
        op.setup = Some(s.to_owned());
        e.entity_view(world).set::<Operation>(op);
    }
    let mut meta = e.entity_view(world).try_get::<&OperationMeta>(|m| m.clone()).unwrap_or_default();
    meta.order = pos;
    e.entity_view(world).set::<OperationMeta>(meta);
}

impl Command for SetSetupProbeWorkOffset {
    fn apply(&self, world: &World) {
        match &self.action {
            Action::Add { create, setup_name, op_name, prev_positions } => {
                create.apply(world);
                for (i, (name, _)) in prev_positions.iter().enumerate() {
                    set_op_setup_and_pos(world, name, None, Some((i + 1) as u32));
                }
                set_op_setup_and_pos(world, op_name, Some(setup_name), Some(0));
            }
            Action::Remove { delete } => delete.apply(world),
        }
    }

    fn invert(&self, world: &World) {
        match &self.action {
            Action::Add { create, prev_positions, .. } => {
                create.invert(world);
                for (name, pos) in prev_positions {
                    set_op_setup_and_pos(world, name, None, *pos);
                }
            }
            Action::Remove { delete } => delete.invert(world),
        }
    }
}
