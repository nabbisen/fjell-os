//! 0.52 small item B: **the slot-reuse sequence, across the two structures E-141 broke** -- the task table (`fjell-task`) and the
//! CSpace (`fjell-cap`).
//!
//! `task/destroy.rs` ends a task by (among much else) resetting its CSpace and removing its table slot; `task/spawn.rs` begins the
//! next occupant by taking the slot's real `(index, generation)` and granting a fresh CSpace. E-141 was the interaction: `destroy`
//! bumped every CSpace slot's generation, the successor's grants landed in slots at generation >= 1, and every service -- which
//! addresses a capability by the **raw slot number**, a generation-0 handle -- was refused `GenerationMismatch`. Each half was tested in
//! its own crate; **nothing ran them together**, which is why a restart (the first thing that reuses a slot on purpose) found it.
//!
//! The kernel's `destroy_inner` itself is a sequence of effects over `get_kernel_state()` and is covered only at a boot (the
//! `task-lifecycle` profile). This test is the part of it that is **data**: the id of the old occupant names nothing, the new one's id
//! names the new task, and the new occupant's own raw handles reach its own grants.

use fjell_cap::{
    CSpace, CapHandle, CapKind, CapRights, CapState, Capability, NoLease, ObjectScope, require_cap,
};
use fjell_task::tcb::{Task, TaskTable};

fn grant_one(cs: &mut CSpace, slot: usize) {
    cs.grant(
        slot,
        Capability {
            kind: CapKind::Endpoint,
            object_id: 7,
            rights: CapRights::SEND,
            badge: 0,
            scope: ObjectScope::Any,
            state: CapState::Active,
            parent: None,
            lease: None,
        },
    );
}

fn spawn(table: &mut TaskTable, cs: &mut CSpace) -> fjell_abi::task::TaskId {
    // what `spawn.rs` does, in order: take the slot's REAL (index, generation), build the id from it, then begin the grant section
    let (idx, generation) = table.next_free().expect("a free slot");
    let id = table
        .insert(Task::new(fjell_abi::task::TaskId::new(0, 0), 0, 0, 0))
        .expect("insert");
    assert_eq!(
        (id.index, id.generation),
        (idx, generation),
        "the id is the slot's real one"
    );
    cs.begin_incarnation();
    grant_one(cs, 5);
    cs.finish_grants().expect("a clean grant section");
    id
}

fn destroy(table: &mut TaskTable, cs: &mut CSpace, id: fjell_abi::task::TaskId) {
    // what `destroy.rs` does to these two structures: reset the CSpace (every slot emptied, generation bumped), then remove the slot
    cs.reset();
    assert!(table.remove(id).is_some());
}

/// The raw handle every service uses for its slot-5 capability: generation 0.
fn raw(slot: u16) -> CapHandle {
    CapHandle::new(slot, 0)
}

fn can_send(cs: &CSpace, h: CapHandle) -> bool {
    require_cap(cs, h, CapKind::Endpoint, CapRights::SEND, None, &NoLease).is_ok()
}

#[test]
fn a_successor_in_a_reused_slot_reaches_its_grants_by_the_raw_slot_number_and_the_predecessors_id_names_nothing()
 {
    let mut table = TaskTable::new();
    let mut cs = CSpace::new();

    let first = spawn(&mut table, &mut cs);
    assert!(
        can_send(&cs, raw(5)),
        "the first occupant's raw handle works (a never-used slot is generation 0)"
    );

    destroy(&mut table, &mut cs, first);
    assert!(
        table.get(first).is_none(),
        "the destroyed task's id names nothing"
    );

    let second = spawn(&mut table, &mut cs);
    assert_eq!(
        second.index, first.index,
        "the freed slot is the next one taken"
    );
    assert_eq!(
        second.generation,
        first.generation + 1,
        "...and says it is a new occupant"
    );
    assert!(
        table.get(first).is_none(),
        "the OLD id still names nothing, though its slot is occupied again"
    );
    assert!(table.get(second).is_some());
    // **E-141**: the successor's own raw handle reaches the capability the kernel just granted into that slot
    assert!(
        can_send(&cs, raw(5)),
        "a task in a reused slot can use its own grants (this was GenerationMismatch)"
    );
}

/// Ten reuses in a row: a restart loop is exactly this, and the property must not decay.
#[test]
fn the_property_holds_across_repeated_reuse() {
    let mut table = TaskTable::new();
    let mut cs = CSpace::new();
    let mut id = spawn(&mut table, &mut cs);
    for round in 1..=10u16 {
        destroy(&mut table, &mut cs, id);
        let next = spawn(&mut table, &mut cs);
        assert_eq!(
            (next.index, next.generation),
            (id.index, id.generation + 1),
            "round {round}"
        );
        assert!(
            table.get(id).is_none(),
            "round {round}: the predecessor names nothing"
        );
        assert!(
            can_send(&cs, raw(5)),
            "round {round}: the successor's grants are reachable"
        );
        id = next;
    }
}

/// What the generation still protects: **within** one incarnation, a task's own stale handle is refused. The reversal of 0.49's property
/// is between incarnations only (the dead predecessor's handles are unusable by anyone); this is the part that remains live.
#[test]
fn within_an_incarnation_a_released_slots_old_handle_is_still_stale() {
    let mut table = TaskTable::new();
    let mut cs = CSpace::new();
    let _id = spawn(&mut table, &mut cs);
    cs.delete(raw(5)).expect("release the capability");
    grant_one(&mut cs, 5);
    assert!(
        !can_send(&cs, raw(5)),
        "the old handle to a slot this task released and re-granted is refused"
    );
}

/// Forgetting `reset` is the hazard `finish_grants` exists to catch: a leftover capability in the reused CSpace.
#[test]
fn a_reused_cspace_that_was_not_reset_is_refused_at_the_end_of_the_grant_section() {
    let mut table = TaskTable::new();
    let mut cs = CSpace::new();
    let first = spawn(&mut table, &mut cs);
    assert!(table.remove(first).is_some()); // the slot is released but the CSpace is NOT reset
    let (_i, _g) = table.next_free().expect("slot");
    table
        .insert(Task::new(fjell_abi::task::TaskId::new(0, 0), 0, 0, 0))
        .expect("insert");
    cs.begin_incarnation();
    grant_one(&mut cs, 6); // a different slot than the predecessor's, so slot 5 still holds the old capability
    assert!(
        cs.finish_grants().is_err(),
        "the new occupant would hold a capability nobody granted it"
    );
}
