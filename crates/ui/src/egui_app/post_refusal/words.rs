//! What a person reads of a refused or warned post: one function for each place of
//! the window that shows such a text (the Post window, the Issues card, the toast,
//! the Details notice). The gate and the engine put their own words round the
//! reason; those stay in the text that MCP, scripts and the log get, and in the
//! folded "Gate report" of the Details notice.
//!
//! The mark of a script's message (#8383) stays: it says that the text is not
//! CamCraft's own.
//! Provenance: our own wording over our own gate and engine text.

use camcraft_app::post::engine::SCRIPT_MESSAGE_PREFIX;

/// The heads that the gates put before a reason.
const HEADS: [&str; 2] = ["Agie Wire EDM post blocked - ", "post blocked - "];

/// `why` without the words of the gate and the engine: the "post blocked" head,
/// the count of the warnings, and the place and the call stack of a script error.
/// What stands after the first script mark is the script's and is not touched.
pub(crate) fn shop_text(why: &str) -> String {
    let why = script_reason(why);
    let at = why.find(SCRIPT_MESSAGE_PREFIX).unwrap_or(why.len());
    let (own, said) = why.split_at(at);
    let mut text = own.to_owned();
    for head in HEADS {
        text = text.replace(head, "");
    }
    format!("{}{said}", uncounted(&text).trim_start()).trim_end().to_owned()
}

/// `text` without each "3 warning(s): " and "813 warning(s) in 6 group(s), ...: "
/// (`post_refusal_groups::warning_list`).
fn uncounted(text: &str) -> String {
    const WORD: &str = " warning(s)";
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(WORD) {
        let (before, after) = (&rest[..at], &rest[at + WORD.len()..]);
        let number = before.trim_end_matches(|c: char| c.is_ascii_digit());
        // The list starts after the first colon; "in 6 group(s), ..." is before it.
        let list = after.find(": ").filter(|i| *i == 0 || after.starts_with(" in "));
        match list {
            Some(i) if number.len() < before.len() => {
                out.push_str(number);
                rest = &after[i + 2..];
            }
            _ => {
                out.push_str(&rest[..at + WORD.len()]);
                rest = after;
            }
        }
    }
    out + rest
}

/// The reason of a script error without the engine's own words: the prefix "post
/// engine: post script: ", the word "Error", the script's place and its call
/// stack. The mark stays. The engine writes the stack behind the words, on one
/// line since #8341.
fn script_reason(why: &str) -> std::borrow::Cow<'_, str> {
    let Some((_, said)) = why.split_once("post script: ") else { return why.into() };
    let marked = said.strip_prefix(SCRIPT_MESSAGE_PREFIX);
    let said = marked.unwrap_or(said);
    let said = said.strip_prefix("Error: ").unwrap_or(said);
    let place = said.match_indices(" (").find(|(i, _)| {
        let open = &said[i + 2..];
        open.split(')').next().is_some_and(|inside| inside.contains(".cps:"))
    });
    let end = [place.map(|(i, _)| i), said.find('\n'), said.find("    at ")].into_iter().flatten().min();
    let said = said[..end.unwrap_or(said.len())].trim_end();
    if marked.is_some() { format!("{SCRIPT_MESSAGE_PREFIX}{said}").into() } else { said.into() }
}

#[cfg(test)]
#[path = "words_tests.rs"]
mod tests;
