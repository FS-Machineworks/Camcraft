# docs/decisions - #8829

## #8829 - Agie post: the missing setup is named before the mount and machine checks

**What was decided.** The native Agie door asks for a missing setup before the checks that judge the mount and the machine, and refuses with the walk's own reason through `Refusal::of_walk`, so the `missing_setup` finding rides along like every other post door (#8804). The ask is the new `missing_setup` in `crates/app/src/posting_agie.rs`: the first operation of the program whose setup reference names a setup that is gone, in `missing_setup_problem`'s words - the same list and the same text the walk refuses on. It is called in two places: at the top of `checked`, before `mounts::single` and the machine check; and in the one-mount branch of `post_mounts_with`, before the `AGIE_ONE_MOUNT` refusal. Every earlier refusal keeps its own case: a group on two real machines still reads "requires a single mount and setup", and a job on the wrong machine still reads the machine-profile line.

**Why.** The issue's table, from the counted review of #8804: an operation that names a setup that is gone posts on the document's machine, so when only a setup owns the AGIECUT machine the mount or the machine check refuses first - in words that do not name the cause, and the client gets no data line. Both refusals are safe (nothing posts); the finding was the missing half.

**What was considered and dropped.**

- An ungated early ask at the top of `post_mounts_with`, for every door: dropped. The other doors already refuse a missing setup through their walks with the finding; moving the ask earlier would reorder their refusals for a job that has both a missing setup and another fault, which the issue does not ask for.
- Running the whole walk (`program_ops`) before the mount checks: dropped. It would reorder every other refusal of the Agie door (the job name, the op count, the group laws) the same way. The issue asks for the missing setup alone, and `missing_setup_problem` reads exactly that.
- Changing `AGIE_ONE_MOUNT` or the machine-profile text to name the setup: dropped. "Keep each refusal" - the texts stay for their own cases; the missing setup is a refusal of its own, ahead of them.

**What it would cost to change later.** Little: the two `if let` blocks and the one helper. Removing them returns the two jobs of the table to text-only refusals, the state this issue removes.

## #8829 - register the agie_native test target in crates/app/Cargo.toml

**What was decided.** `tests/agie_native.rs` is registered again as its own `[[test]]` target in `crates/app/Cargo.toml`.

**Why.** The suite fell out of the build when #7004 consolidated the app test targets: `autotests = false` means a file of `tests/` builds only as a module of a `tests/roots/` root or as its own `[[test]]`, and `agie_native.rs` was neither - it was never registered in the package's whole history (`git log -S agie -- crates/app/Cargo.toml` is empty). The whole suite, 13 modules including the existing missing-setup pin of #8804, has been silently uncompiled and unrun since. The test requirement of this issue cannot be met against a target that does not exist, and the red and green evidence of this fix needs the pins to run.

**What was considered and dropped.**

- Moving the suite under `tests/roots/` as a module of an existing root: dropped. The roots group plain file tests, and the Cargo.toml rule itself names "starts its own test binary" as the case for a target of its own - `agie_native` runs `camcraft-cli` for every pin.
- Running the pins through a scratch harness with no registration: dropped. The pins must exist as a real target for the reviewer and for CI; a scratch run proves nothing to the record.
- Filing a separate issue for the dead suite: dropped. The registration is a two-line change that this issue's own tests need; it is recorded here and in the PR body.

**What it would cost to change later.** Removing the entry returns the suite to its dead state (uncompiled, unrun) and drops one step from the batch plan.