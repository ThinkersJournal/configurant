// SPDX-License-Identifier: MIT OR Apache-2.0
//! Migrating the file: choose one of [`configurant::Schema::migration_choices`], read what it changes,
//! confirm. Only key names and versions are drawn, never the file's text.

use configurant::{Migrated, MigrationChoice};
use eframe::egui;

use crate::{Act, App, Mode, summary};

/// The list of migrations and, once one is picked, its review.
pub(crate) struct Migrate {
    choices: Vec<MigrationChoice>,
    picked: usize,
    review: Option<Migrated>,
    /// The file is outdated and cannot be edited as it is: the only way back is out.
    due: bool,
}

impl App<'_> {
    /// Offer "Migrate" for a file holding `text`.
    #[must_use]
    pub fn with_file_text(mut self, text: String) -> Self {
        self.file_text = text;
        self
    }

    /// Start at the review of the migration an outdated file needs; the session must hold the values of the
    /// migrated text. Leaving the review closes the front end.
    pub fn with_migration_due(mut self) -> Result<Self, String> {
        let review = self
            .session
            .schema()
            .migrate_choice(&self.file_text, &MigrationChoice::Up)
            .map_err(|e| e.to_string())?;
        self.mode = Mode::Migrate(Box::new(Migrate {
            choices: vec![MigrationChoice::Up],
            picked: 0,
            review: Some(review),
            due: true,
        }));
        self.screen.focus_summary = true;
        Ok(self)
    }

    /// The caller wrote (or failed to write) the file for an [`crate::Effect::Migrate`].
    pub fn migrated(&mut self, result: Result<(), String>) {
        if !matches!(self.mode, Mode::Migrate(_)) {
            return;
        }
        match result {
            Err(e) => self.message = Some(format!("not written: {e}")),
            Ok(()) => {
                self.message = None;
                self.mode = Mode::Done(vec![
                    "The file was migrated; the original is saved beside it as <file>.bak.".into(),
                    "To edit it, start configurant-gui again.".into(),
                ]);
                self.screen.focus_summary = true;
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
            Ok(choices) => {
                self.message = None;
                self.mode = Mode::Migrate(Box::new(Migrate {
                    choices,
                    picked: 0,
                    review: None,
                    due: false,
                }));
            }
        }
    }

    pub(crate) fn pick_migration(&mut self, i: usize) {
        let schema = self.session.schema();
        let Mode::Migrate(m) = &mut self.mode else {
            return;
        };
        let Some(choice) = m.choices.get(i) else {
            return;
        };
        match schema.migrate_choice(&self.file_text, choice) {
            Ok(review) => {
                m.picked = i;
                m.review = Some(review);
                self.message = None;
                self.screen.focus_summary = true;
            }
            Err(e) => self.message = Some(e.to_string()),
        }
    }

    pub(crate) fn leave_migration(&mut self) {
        match &mut self.mode {
            Mode::Migrate(m) if m.review.is_some() => m.review = None,
            _ => self.mode = Mode::List,
        }
        self.message = None;
    }

    pub(crate) fn migration_text(&self) -> Option<String> {
        match &self.mode {
            Mode::Migrate(m) => m.review.as_ref().map(|r| r.text.clone()),
            _ => None,
        }
    }

    pub(crate) fn migrate_ui(&mut self, ui: &mut egui::Ui, escape: bool) -> Option<Act> {
        let Mode::Migrate(m) = &self.mode else {
            return None;
        };
        let due = m.due;
        let mut act = escape.then_some(if due { Act::Quit } else { Act::LeaveMigration });
        ui.heading("Migrate the file");
        let Some(review) = &m.review else {
            for (i, c) in m.choices.iter().enumerate() {
                if ui.button(c.to_string()).clicked() {
                    act = Some(Act::PickMigration(i));
                }
            }
            self.message_ui(ui);
            if ui.button("Cancel").clicked() {
                act = Some(Act::LeaveMigration);
            }
            return act;
        };
        let mut text = Vec::new();
        if due {
            text.push("This file is older than the schema and must be migrated first.".to_owned());
        }
        text.push("Nothing is written until you confirm.".to_owned());
        text.push(format!("{}:", m.choices[m.picked]));
        text.extend(review.changes.iter().map(|c| format!("- {c}")));
        if review.changes.is_empty() {
            text.push("- only the version number changes".to_owned());
        }
        summary(ui, &mut self.screen.focus_summary, text.join("\n"));
        self.message_ui(ui);
        ui.horizontal(|ui| {
            if ui.button("Write the file").clicked() {
                act = Some(Act::WriteMigration);
            }
            if ui.button(if due { "Quit" } else { "Go back" }).clicked() {
                act = Some(if due { Act::Quit } else { Act::LeaveMigration });
            }
        });
        act
    }
}
