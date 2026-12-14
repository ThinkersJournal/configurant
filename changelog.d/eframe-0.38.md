kind: **BREAKING**: the GUI uses eframe 0.38
---
**Breaking:** `configurant-gui`'s public `App::ui` takes `&mut egui::Ui`, so code that embeds it must move to `egui` 0.38
(and `eframe` 0.38 if it uses it).

`configurant-gui` moves to `eframe` and `egui_kittest` 0.38.0 (`accesskit` 0.25.2). The three waived unmaintained notices
(`zvariant`, `zbus_names`, `zvariant_derive`) are unchanged and still reached only by `configurant-gui`.
A schema edit's parse error now gives the line. Correction to 0.11.6: parse errors do not quote the offending line or a value,
but an unknown field or variant name is still shown.
`Cargo.lock` takes `pin-project-lite` 0.2.19 in place of 0.2.17, which is yanked.
Documentation: README, upgrading notes and threat note corrected after checking their claims against the code.
Releases up to 0.11.4 could show schema text in parse errors; check your logs if a schema held a secret.
