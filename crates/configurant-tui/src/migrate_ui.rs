// SPDX-License-Identifier: MIT OR Apache-2.0
//! Migrating the file: choose one of [`configurant::Schema::migration_choices`], read what it changes,
//! confirm. Only key names and versions are drawn, never the file's text.

use configurant::{Migrated, MigrationChoice};
use ratatui::Frame;
use ratatui::crossterm::event::KeyCode;
use ratatui::widgets::{Paragraph, Wrap};

use crate::{App, Effect, Mode};

/// The list of migrations and, once one is picked, its review.
pub(crate) struct Migrate {
    choices: Vec<MigrationChoice>,
    cursor: usize,
    review: Option<Migrated>,
    /// The file is outdated and cannot be edited as it is: saying no leaves.
    due: bool,
}

impl App<'_> {
    /// Offer "Migrate" (key `m`) for a file holding `text`.
    #[must_use]
    pub fn with_file_text(mut self, text: String) -> Self {
        self.file_text = text;
        self
    }

    /// Start at the review of the migration an outdated file needs; the session must hold the values of the
    /// migrated text. `n` then closes the front end.
    pub fn with_migration_due(mut self) -> Result<Self, String> {
        let review = self
            .session
            .schema()
            .migrate_choice(&self.file_text, &MigrationChoice::Up)
            .map_err(|e| e.to_string())?;
        self.mode = Mode::Migrate(Box::new(Migrate {
            choices: vec![MigrationChoice::Up],
            cursor: 0,
            review: Some(review),
            due: true,
        }));
        Ok(self)
    }

    /// The caller wrote (or failed to write) the file for an [`Effect::Migrate`].
    pub fn migrated(&mut self, result: Result<(), String>) {
        if !matches!(self.mode, Mode::Migrate(_)) {
            return;
        }
        match result {
            Err(e) => self.message = Some(format!("not written: {e}")),
            Ok(()) => {
                self.mode = Mode::Done(vec![
                    "The file was migrated; the original is saved beside it as <file>.bak.".into(),
                    "To edit it, start configurant-tui again.".into(),
                    "Press any key to leave.".into(),
                ]);
            }
        }
    }

    pub(crate) fn can_migrate(&self) -> bool {
        self.session
            .schema()
            .migration_choices(&self.file_text)
            .is_ok_and(|c| !c.is_empty())
    }

    pub(crate) fn start_migrate(&mut self) {
        if !self.session.review().is_empty() {
            self.message = Some("review or unstage your changes before migrating".into());
            return;
        }
        match self.session.schema().migration_choices(&self.file_text) {
            Err(e) => self.message = Some(e.to_string()),
            Ok(c) if c.is_empty() => self.message = Some("nothing to migrate".into()),
            Ok(choices) => {
                self.mode = Mode::Migrate(Box::new(Migrate {
                    choices,
                    cursor: 0,
                    review: None,
                    due: false,
                }));
            }
        }
    }

    pub(crate) fn migrate_key(&mut self, code: KeyCode) -> Effect {
        let schema = self.session.schema();
        let Mode::Migrate(m) = &mut self.mode else {
            return Effect::None;
        };
        if let Some(review) = &m.review {
            match code {
                KeyCode::Char('y') => return Effect::Migrate(review.text.clone()),
                KeyCode::Char('n') | KeyCode::Esc if m.due => return Effect::Quit,
                KeyCode::Char('n') | KeyCode::Esc => {
                    m.review = None;
                    self.message = None;
                }
                _ => {}
            }
            return Effect::None;
        }
        match code {
            KeyCode::Down | KeyCode::Char('j') => {
                m.cursor = (m.cursor + 1).min(m.choices.len().saturating_sub(1));
            }
            KeyCode::Up | KeyCode::Char('k') => m.cursor = m.cursor.saturating_sub(1),
            KeyCode::Enter => match schema.migrate_choice(&self.file_text, &m.choices[m.cursor]) {
                Ok(review) => {
                    m.review = Some(review);
                    self.message = None;
                }
                Err(e) => self.message = Some(e.to_string()),
            },
            KeyCode::Esc | KeyCode::Char('q') => {
                self.mode = Mode::List;
                self.message = None;
            }
            _ => {}
        }
        Effect::None
    }

    pub(crate) fn draw_migrate(&self, frame: &mut Frame, m: &Migrate) {
        let mut lines = Vec::new();
        if let Some(review) = &m.review {
            if m.due {
                lines.push("This file is older than the schema and must be migrated first.".into());
            }
            lines.push("Review: nothing is written until you confirm.".into());
            lines.push(format!("\n{}:", m.choices[m.cursor]));
            lines.extend(review.changes.iter().map(|c| format!("  - {c}")));
            if review.changes.is_empty() {
                lines.push("  - only the version number changes".into());
            }
        } else {
            lines.push("Migrate the file\n".to_owned());
            for (i, c) in m.choices.iter().enumerate() {
                let mark = if i == m.cursor { ">" } else { " " };
                lines.push(format!("{mark} {c}"));
            }
        }
        if let Some(message) = &self.message {
            lines.push(format!("\n{message}"));
        }
        lines.push(match (&m.review, m.due) {
            (None, _) => "\nUp/Down select   Enter review   Esc back".into(),
            (Some(_), false) => "\ny write the file   n / Esc go back".into(),
            (Some(_), true) => "\ny write the file   n / Esc quit".to_owned(),
        });
        frame.render_widget(
            Paragraph::new(lines.join("\n")).wrap(Wrap { trim: false }),
            frame.area(),
        );
    }
}
