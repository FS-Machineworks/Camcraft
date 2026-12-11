## #6546 - 2D Chamfer on a reduced-fidelity STEP: keep the refusal, name the right action

**Decided.** The refusal stays. Only its advice changes. When the coarse
chord was set by the tolerance that the STEP file states (`file_tolerance`,
general cause), the refusal names one action: export the file again with a
tighter tolerance. It says that a larger facet budget does not raise a
tolerance that the file states. Other causes keep their own advice.

**Where it is decided.** `operation::fidelity_law::excess_aware` returns false
for the cone rides (2D Chamfer, Deburr) and the engrave rides. `model_fidelity::op_problem`
turns that into the refusal. The tolerance in the text is the model's chord
(the plate file states 0.01 mm uncertainty, which gives about 0.025 mm
true-surface bound). The promise cap is 0.005 mm (`step::CHORD_CAP`).

**Why not verify the chamfer within the model tolerance.** The chamfer ride
is the mesh edge by construction. No verify law holds it to a tolerance
against the model, so the cut can stand off the true edge by the mesh chord
error, which no reading of that mesh can bound. A depth and width above the
tolerance does not change that. Deburr also finds its edges by facet bend,
which a coarse mesh makes false. To post such a cut, the project needs a
stated ride accuracy: a new promise of the maintainer (#1053), not a
tightened one. A silent pass would be a verification-floor breach.

**Dropped.** A "post with a note" arm for large chamfers (new promise, safety
floor). A new `CoarseCause` variant for the file tolerance (changes the saved
project; the existing `file_tolerance` flag is enough).

**Cost to change.** Low for the text. A ride accuracy promise would need its
own issue, a law and a gate.
