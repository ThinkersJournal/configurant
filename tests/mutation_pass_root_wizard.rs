// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mutation pass 2026-12-18, `src/wizard.rs` (`docs/MUTATION.md`): resuming keeps only known, distinct steps; a step an edit hides is left
//! at once; a step reached earlier but ahead of the current one is still to do; the review can go back.

use std::collections::BTreeMap;

use configurant::edit::Session;
use configurant::view::{Driver, Event};
use configurant::wizard::{Wizard, WizardState};
use configurant::{Loader, Needs, Schema};

const CANARY: &str = "canary-s3cr3t-value";

const SCHEMA: &str = r#"
[project]
name = "demo"
version = "0.1.0"
summary = "a demo"
schema_version = 1
env_prefix = "DEMO_"

[[value]]
key = "app.name"
type = "string"
required = true
description = "app name"

[[value]]
key = "mode"
type = "enum"
choices = ["server", "client"]
default = "client"
description = "what to run"

[[value]]
key = "server.port"
type = "int"
default = 8080
description = "listen port"

[[value]]
key = "api.token"
type = "string"
secret = true
env = "DEMO_API_TOKEN"
description = "api token"

[[step]]
id = "name"
title = "Name it"
keys = ["app.name"]

[[step]]
id = "mode"
title = "What do you want to run?"
keys = ["mode"]

[[step]]
id = "net"
title = "Where should it listen?"
intro = "Most people keep the default."
keys = ["server.port"]
when = { key = "mode", equals = "server" }

[[step]]
id = "secrets"
title = "Credentials"
keys = ["api.token"]
"#;

fn config(schema: &Schema) -> configurant::Config {
    // `app.name` is required with no default, so a file sets it, as an installer's seed file would.
    let env = BTreeMap::from([("DEMO_API_TOKEN".to_owned(), CANARY.to_owned())]);
    Loader::new(schema)
        .env(env)
        .file("app.toml", "[app]\nname = \"seed\"\n")
        .build()
        .expect("loads")
}

fn with<R>(f: impl FnOnce(&mut Wizard<'_>) -> R) -> R {
    let schema = Schema::parse(SCHEMA).expect("valid");
    let cfg = config(&schema);
    let mut w = Wizard::new(Driver::new(Session::new(&cfg, None), Needs::default()));
    f(&mut w)
}

fn ev(text: &str) -> Event {
    serde_json::from_str(text).expect("event parses")
}

fn at(w: &Wizard<'_>) -> Option<String> {
    w.view().wizard.expect("wizard view").current
}

#[test]
fn resume_keeps_each_known_step_once_and_drops_an_unknown_one() {
    let schema = Schema::parse(SCHEMA).expect("valid");
    let cfg = config(&schema);
    let state: WizardState =
        serde_json::from_str(r#"{"current":"mode","reached":["name","ghost","name","mode"]}"#)
            .expect("parses");
    let w = Wizard::resume(
        Driver::new(Session::new(&cfg, None), Needs::default()),
        state,
    );
    let mut reached = w.state().reached;
    reached.sort();
    assert_eq!(reached, ["mode", "name"]);
}

#[test]
fn an_edit_that_hides_the_current_step_moves_on_to_the_next_shown_one() {
    with(|w| {
        let _ = w.apply(ev(r#"{"event":"set","key":"mode","text":"server"}"#));
        let _ = w.apply(ev(r#"{"event":"next"}"#));
        let _ = w.apply(ev(r#"{"event":"next"}"#));
        assert_eq!(at(w).as_deref(), Some("net"));
        let _ = w.apply(ev(r#"{"event":"set","key":"mode","text":"client"}"#));
        assert_eq!(
            at(w).as_deref(),
            Some("secrets"),
            "net is hidden now, so the wizard moves on"
        );
    });
}

#[test]
fn a_step_reached_earlier_but_ahead_of_the_current_one_is_still_to_do() {
    with(|w| {
        let _ = w.apply(ev(r#"{"event":"next"}"#));
        let _ = w.apply(ev(r#"{"event":"next"}"#));
        assert_eq!(at(w).as_deref(), Some("secrets"));
        let _ = w.apply(ev(r#"{"event":"back"}"#));
        let v = w.view().wizard.expect("wizard view");
        let states: Vec<(&str, &str)> = v.steps.iter().map(|s| (s.id.as_str(), s.state)).collect();
        assert_eq!(
            states,
            [
                ("name", "done"),
                ("mode", "current"),
                ("net", "hidden"),
                ("secrets", "todo")
            ]
        );
    });
}

#[test]
fn the_review_offers_back_and_the_first_step_does_not() {
    with(|w| {
        assert!(!w.view().wizard.expect("wizard view").can_back);
        for _ in 0..3 {
            let _ = w.apply(ev(r#"{"event":"next"}"#));
        }
        let v = w.view().wizard.expect("wizard view");
        assert!(v.at_review);
        assert!(v.can_back, "the review can go back to the last step");
    });
}
