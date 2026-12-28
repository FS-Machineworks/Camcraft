## #9717 - the typed room of a stock belongs to one setup

**What was decided.** The room draft of the Stock page ("Add sides", "Add
top", "Add bottom", "Add all round") remembers the document and the stock name
that it belongs to. When another setup or document opens, the draft goes to
the start value of 2 mm, and then the setup's own stock is read over it. The
"Quick op" form has one draft for each setup.

**Why.** The draft was one for the window. A setup without a room of its own
showed the number typed for the setup before it, and "Around the model" sized
the stock with that number.

**What follows.** The name of a stock is fixed when its setup is created
(`Setup2/Stock`, also before the stock is made), and no command renames a
setup, so a first fit does not reset the draft. A stock whose room cannot be
read back (a cylinder on a mill, a turned box) starts from 2 mm again after
the user leaves its setup and comes back. The quick-op draft follows the name
of the setup: when a project without a setup gets its first one, the form
starts new. If a rename of setups comes, it must carry both keys.

**Dropped.** One stored room draft for each setup: more state than the issue
asks for. "Add to clamp" of a lathe: its start value is 0 and a proposed bar
has 25 mm, so a reset would shorten what the chuck holds; it needs its own
decision. The "Hole pattern" form also has one draft for each document, and
the issue does not name it.

**Cost to change later.** One field and one branch in `state_stock_pose.rs`,
and one id in `stock_quick_op.rs`.
