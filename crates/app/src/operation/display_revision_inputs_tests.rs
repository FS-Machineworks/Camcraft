//! A direct write of a record that a kept display answer reads moves the
//! revision, also when no command of the history wrote it.
//! Provenance: CamCraft's frame cost rule (#2238).

use crate::model;
use crate::operation::display_revision;
use crate::schema::OperationMeta;
use crate::world::new_world;

#[test]
fn a_direct_write_moves_the_revision_and_a_read_does_not() {
    let world = new_world();
    let e = model::spawn(&world, "Mark");
    let first = display_revision(&world);
    assert_eq!(display_revision(&world), first, "a read moves nothing");
    let moved = |what: &str, write: &dyn Fn()| {
        let before = display_revision(&world);
        write();
        assert_ne!(display_revision(&world), before, "{what}");
    };
    moved("the place in the program", &|| { e.entity_view(&world).set(OperationMeta { order: Some(2), ..Default::default() }); });
    moved("no place", &|| { e.entity_view(&world).remove(world.component::<OperationMeta>()); });
}
