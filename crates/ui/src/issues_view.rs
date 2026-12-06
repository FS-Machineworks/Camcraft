//! The Issues card's view state (#5887): which operation's row the card
//! shows as the one to read, and the one-shot ask to reveal it. A failed
//! generation asks for the reveal, and so does a click on the "failed" word
//! of a Browser row; the dock opens the card on its next pass. View state:
//! immediate-mode, never a command, never in the project file.
//! Provenance: our own code; no HSMWorks material involved.

/// The reveal ask and the selected row of the Issues card.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IssuesView {
    /// An operation whose row the card must open at. Taken by the dock.
    pub reveal: Option<String>,
    /// The operation whose row the card marks.
    pub selected: Option<String>,
    /// The marked row is scrolled into view once, on the next draw.
    pub scroll: bool,
}

impl IssuesView {
    /// Ask for the card to open at `operation`'s row.
    pub fn ask(&mut self, operation: &str) {
        self.reveal = Some(operation.to_owned());
    }

    /// The dock opened the card: mark the row and scroll to it once.
    pub fn arrive(&mut self, operation: String) {
        self.selected = Some(operation);
        self.scroll = true;
    }
}
