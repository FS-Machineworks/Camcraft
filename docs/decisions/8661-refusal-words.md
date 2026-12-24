## #8661 - A refused post gives its reason without the words of the gate and the engine

**Decided.** One function, `post_refusal::words::shop_text`, gives the words for each
place of the window that shows a refused or warned post. "post blocked", the count of
the warnings, the advice for MCP clients and the place and call stack of a script error
go. The raw text stays in MCP, scripts, the log and the folded "Gate report".

- **The mark "[script message]" stays** (#8383): it says that a text is not CamCraft's
  own. What stands after the first mark is not touched.
- **Dropped:** to change the text at its source. MCP clients and scripts read it, and the
  count and the head are of use there.

**Cost to change later:** one function and its table test.
