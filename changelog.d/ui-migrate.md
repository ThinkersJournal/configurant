kind: **BREAKING**: `Effect::Migrate` in both front ends; they now migrate configuration files
---
`configurant-tui` and `configurant-gui` migrate configuration files (ROADMAP 56): an outdated file opens at a review instead of being refused, and `m` / "Migrate" offers every form of `configurant migrate`. Both take `--mount NAME=FILE`. New in the library: `Schema::migration_choices`, `Schema::migrate_choice` and `MigrationChoice`. BREAKING for code that matches `configurant_tui::Effect` or `configurant_gui::Effect` exhaustively: each gains a `Migrate` variant.
