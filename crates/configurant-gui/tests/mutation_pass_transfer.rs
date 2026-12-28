// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mutation pass 2026-12-17 (`docs/MUTATION.md`): the endpoint prompt's hints and the review's plan and restart lines.

use std::collections::BTreeMap;

use configurant::edit::{Confirmed, Session};
use configurant::persistant::{Durability, PersistantModule, TransferJob};
use configurant::{Config, Loader, Modules, Needs, Schema};
use configurant_gui::{App, Effect, TransferSetup};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

const SCHEMA: &str = r#"
[project]
name = "demo"
version = "0.1.0"
summary = "a demo"
schema_version = 1

[[value]]
key = "storage.backend"
type = "string"
default = "memory"
description = "where records are kept"
provider = "persistant"
restart = true
"#;

fn module() -> PersistantModule {
    PersistantModule::new().min_durability(Durability::Volatile)
}

fn setup(endpoints: &[(&str, &str)]) -> TransferSetup {
    TransferSetup {
        module: module(),
        needs: Needs::default(),
        endpoints: endpoints
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect::<BTreeMap<_, _>>(),
    }
}

struct State<'a> {
    app: App<'a>,
    written: Option<Confirmed>,
    job: Option<TransferJob>,
}

/// A config whose backend is `fs`, with the module registered.
fn world() -> (Config, Modules) {
    let schema = Schema::parse(SCHEMA).unwrap();
    let mut modules = Modules::new();
    modules.register(Box::new(module())).unwrap();
    let config = Loader::new(&schema)
        .modules(&modules)
        .file("demo.toml", "[storage]\nbackend = \"fs\"\n")
        .build()
        .unwrap();
    (config, modules)
}

fn harness<'a>(
    config: &'a Config,
    modules: &'a Modules,
    transfer: Option<TransferSetup>,
) -> Harness<'a, State<'a>> {
    let mut app = App::new(Session::new(config, Some(modules)));
    if let Some(t) = transfer {
        app = app.with_transfer(t);
    }
    Harness::new_ui_state(
        |ui, s: &mut State| match s.app.ui(ui) {
            Effect::None | Effect::Quit => {}
            Effect::Write(c) => s.written = Some(c),
            Effect::Transfer(j) => s.job = Some(j),
            Effect::Migrate(_) => {}
            #[cfg(feature = "scan")]
            _ => {}
        },
        State {
            app,
            written: None,
            job: None,
        },
    )
}

fn click(h: &mut Harness<'_, State<'_>>, label: &str) {
    h.get_by_label(label).click();
    h.run();
}

fn confirm_the_switch(h: &mut Harness<'_, State<'_>>) {
    click(h, "Edit");
    h.get_by_label("New value").type_text("memory");
    h.run();
    click(h, "Stage");
    click(h, "Review and confirm");
    click(h, "Write the file");
}

#[test]
fn each_endpoint_says_what_it_takes() {
    let (config, modules) = world();
    let mut h = harness(&config, &modules, Some(setup(&[])));
    confirm_the_switch(&mut h);
    // The file backend opens from a path, the memory backend takes nothing.
    assert!(h.query_by_label("(a directory or file path)").is_some());
    assert!(h.query_by_label("(nothing: leave it empty)").is_some());
    assert!(
        h.query_by_label_contains("not offered by this build")
            .is_none()
    );
}

#[test]
fn the_review_lists_the_plan_and_says_whether_a_transfer_runs_first() {
    for (transfer, expected) in [
        (
            Some(setup(&[])),
            "Plan (a data transfer runs first, then the file is written):",
        ),
        (None, "Plan (shown, not run by this front end):"),
    ] {
        let (config, modules) = world();
        let mut h = harness(&config, &modules, transfer);
        click(&mut h, "Edit");
        h.get_by_label("New value").type_text("memory");
        h.run();
        click(&mut h, "Stage");
        click(&mut h, "Review and confirm");
        assert!(h.query_by_label_contains(expected).is_some());
        assert!(
            h.query_by_label_contains("Restart needed for: storage.backend")
                .is_some()
        );
    }
}

#[test]
fn only_enter_in_an_endpoint_box_starts_the_copy_not_just_leaving_it() {
    // Mutation pass 2026-12-17: `lost_focus() && Enter` survived being `||`.
    let (config, modules) = world();
    let mut h = harness(&config, &modules, Some(setup(&[("fs", "/some/dir")])));
    confirm_the_switch(&mut h);
    h.get_by_label("Source endpoint of `fs`").focus();
    h.run();
    h.key_press(eframe::egui::Key::Tab);
    h.run();
    assert!(h.state().job.is_none(), "leaving the box is not a start");
    h.get_by_label("Source endpoint of `fs`").focus();
    h.run();
    h.key_press(eframe::egui::Key::Enter);
    h.step();
    h.step();
    assert!(h.state().job.is_some(), "Enter in the box starts the copy");
}
