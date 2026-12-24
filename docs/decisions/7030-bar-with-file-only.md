## #7030 - The application bar has the File menu only

**Decided.** The menus Edit, View, Operations, Window and Help are out of the application bar. The rows and the code of these menus stay, behind the constant `panes::MENUS_IN_BAR`, so a setting can bring them back.

- Each command that they list has another way in: the ribbon row, the buttons of the bar, Panel setups (one check for each panel and for the ribbon, the saved setups, the reset), Settings, and the command search (key S).
- The search names no path to a menu that is not in the bar.

**Why.** The ribbon row (#7632) and the search have the commands with their names. A second list of the same commands beside them made two places to look.

**Read with it.** `7632-one-ribbon-row.md` says "the Edit menu", "the View menu" and "the Operations menu" for the place of some commands. With this change those places are the ones named above.

**Dropped.** The removal of the menu code: a preference that shows the menus is a follow-up.

**Cost to change later.** One constant.
