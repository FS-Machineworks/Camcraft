## #8878 - An operation on the carried stock goes along with its part

**Decided.** `turn_places` asks one function which stock an operation on
`SrcRef::Stock` cuts (`bodies::standing_stock`). In a setup that takes what the
setup before it leaves, this is the stock of the setup where the carry starts.
The move of the part, the move of a fixture, the paste, the load of an older
file and the review of a pattern folder all use it. So an operation in Setup2
goes along or asks as the same operation in Setup1 does.

**Why.** The old lookup gave `Setup2/Stock`. A setup that takes the carried
stock can have no such entity. Then no part was found, nothing went along,
nothing asked, and the old holes posted.

- **A refused carry still names its stock.** The program does not post then, but
  the places must stay on the part: the user can repair the carry later, and
  nothing would ask at that time.
- **A block of the setup itself does not count while the setup takes the carried
  stock.** The generation reads the carried stock too (#7859).
- **A DXF profile keeps the stock of its own setup.** Its face is read there
  (`sketch::stock_face`), so its places ride that stock.

**Cost.** A review of the copies of a pattern folder stores the shape and the
turn of the stock. For a folder on the carried stock it now stores those of the
stock where the carry starts. A file with an older review of such a folder can
ask one more time.

**Dropped.** `setup_stock::effective_stock_entity_name`: it gives no name when
the carry is refused, so the places would stay behind with no message.
