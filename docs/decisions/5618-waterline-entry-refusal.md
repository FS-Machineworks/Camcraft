## #5618 - Refuse a finish when its requested waterline entry ramp fails

**What was decided:** The 3D Finish entry guard refuses a path that reports a refused waterline entry ramp. It checks before the centre-cutting exemption and after a forced ramp retry. The operation receives a named generation error. The rejected path cannot become a new cached toolpath.

**Why:** A rejected ramp currently leaves a straight plunge in the generated path. The model clearance check does not prove that this descent clears the stock. A centre-cutting ball nose bypasses the existing plunge guard. A note alone therefore permits an entry whose safety was not proved.

This change conservatively refuses the reported fallback. It uses the existing diagnostic-prefix convention of the motion entry refusals. It does not claim to audit the stock shape, extend a pass into air, or construct a safe ramp along the pass. It can refuse an entry that would be safe with a more complete stock proof. The raw motion generators keep their existing output; the shared application generation path applies this guard.

**Considered and dropped:** A stock-core audit needs more than the present stock top and XY footprint. The application also omits that stock reading for centre-cutting tools. A new typed path status would broaden the shared cutter-location data model. Changing the ring entry planner would overlap the open cavity-waterline and generation-progress work. These alternatives need their own geometry proof and tests. They are not required to stop the unsafe fallback from passing this guard.

**Cost to change later:** A later change can replace the refusal with a certified entry from air or along the pass. It must prove clearance against the incoming stock and preserve the regression test's safe-output-or-refusal contract. A typed diagnostic can replace the text convention when its producer and consumers change together.
