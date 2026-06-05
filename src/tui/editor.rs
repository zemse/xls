//! A thin wrapper over [`tui_textarea::TextArea`] for single-line text entry
//! (the formula bar and modal dialogs).

use ratatui::prelude::*;
use tui_textarea::{CursorMove, Input, TextArea};

/// A single-line text editor.
pub struct Editor {
    area: TextArea<'static>,
}

impl Editor {
    /// Create an editor seeded with `text`, cursor at end.
    pub fn new(text: &str) -> Self {
        let mut area = TextArea::new(vec![text.to_string()]);
        area.set_cursor_line_style(Style::default());
        area.move_cursor(CursorMove::End);
        Editor { area }
    }

    /// The current single-line content.
    pub fn text(&self) -> String {
        self.area.lines().join("\n")
    }

    /// Feed a crossterm key/paste event into the editor. Returns true if the
    /// content changed.
    pub fn input(&mut self, input: impl Into<Input>) -> bool {
        self.area.input(input)
    }

    /// The underlying text area; in tui-textarea 0.7 a `&TextArea` is itself a
    /// `Widget`, so render it via `Frame::render_widget(editor.widget(), area)`.
    pub fn widget(&self) -> &TextArea<'static> {
        &self.area
    }
}

impl Default for Editor {
    fn default() -> Self {
        Editor::new("")
    }
}
