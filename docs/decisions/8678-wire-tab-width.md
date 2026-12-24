## #8678 - a wire tab narrower than the cutting wire is refused at generation

**What was decided.** A tabbed wire cut whose stated tab width is less than
the diameter of the operation's cutting wire is refused when the path is
generated, by name: "the tab width 0.200 mm is narrower than the cutting
wire's diameter 0.250 mm - a tab must leave at least one wire diameter of
steel to hold the slug". A tab as wide as the wire, or wider, generates as
before.

**Why.** Before, only a positive width was checked, so a 0.20 mm tab on a
0.25 mm wire generated. A tab of less steel than one wire diameter is not a
tab that holds the slug.

**Dropped.** The measured check of the steel left at the plate edge, at a
pocket mouth and between neighbouring cuts is not part of this change: it
would reverse existing accepted cases (a 0.70 mm bridge between cuts) and
is a separate decision. The change reads only the stated width.

**Already generated paths.** The stamp of a wire operation is not changed:
a project that holds a path generated with such a tab keeps it up to date
and posts it as before (measured on main: a path generated with a 0.20 mm
tab on a 0.25 mm wire passes the post gate with no problem and posts). The
refusal comes at the next Generate.

**Cost to change later.** Low: one comparison in `motion/src/wire_edm/tabs.rs`.
