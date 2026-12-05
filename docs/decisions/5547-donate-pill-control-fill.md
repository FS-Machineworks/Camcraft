## #5547 - The Donate pill is a control, not a second primary

**Chosen:** the Donate pill of the app bar wears the control fill
(`Tokens::field_bg`) with the body text (`Tokens::text`), built by
`donate_pill()` in `crates/ui/src/egui_app/panes/app_bar.rs`. It never wears
the accent fill, dark or light. The accent fill stays with the one primary
action of a surface (Generate on the operation page) and with the open
operation tab.

**Supersedes:** the Donate row of `5546-accent-text-fill.md`. That record
kept the Donate pill on `Tokens::accent_fill()` with a 4.5:1 label; its other
fills (the open operation tab, "New blank") are unchanged. The test
`the_donate_pill_is_a_normal_control_that_reads_at_the_body_floor` asserts
the fill is not the accent and that both the pill's `ink` and the kit's app
bar text read 4.5:1 (`contrast::BODY`) on it, in both built-in themes.

**Why:** a second accent-filled control next to Generate makes two primaries
(#5547). The control fill needs no darker accent variant to reach 4.5:1.

**Considered and dropped:** a ghost pill (no fill) - it reads as plain text
beside the other bar controls; a darker accent fill (#5546) - still a second
primary.

**Cost to change:** one line in `donate_pill()`; the test names the pair.
