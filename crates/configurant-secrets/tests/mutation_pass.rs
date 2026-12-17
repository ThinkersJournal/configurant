// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tests written to kill the survivors of the 2026-12-17 mutation pass (`docs/MUTATION.md`): each fails when the
//! named mutant is applied to `crates/configurant-secrets/src/lib.rs`.

use std::collections::BTreeMap;
use std::time::Duration;

use configurant::Schema;
use configurant_secrets::{
    ResolveError, ResolveErrors, SecretSource, SecretValue, SourceFailure, Sources, resolve,
};

const CANARY: &str = "hunter2-canary";

struct Fake;

impl SecretSource for Fake {
    fn name(&self) -> &str {
        "fake"
    }
    fn fetch(&self, _reference: &str) -> Result<SecretValue, SourceFailure> {
        Ok(SecretValue::new(CANARY))
    }
}

fn schema(source: &str) -> Schema {
    Schema::parse(&format!(
        "[project]\nname='demo'\nversion='0.1.0'\nsummary=''\nschema_version=1\n\n\
         [[value]]\nkey='api.token'\ntype='string'\nsecret=true\nenv='DEMO_TOKEN'\nsource='{source}'\ndescription='t'\n"
    ))
    .expect("valid")
}

fn sources() -> Sources {
    let mut s = Sources::new();
    s.register(Box::new(Fake)).unwrap();
    s
}

fn run(source: &str, env: &[(&str, &str)]) -> Result<configurant_secrets::Resolved, ResolveErrors> {
    let env: BTreeMap<String, String> = env
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    resolve(&schema(source), &sources(), &env, Duration::from_secs(5))
}

#[test]
fn several_errors_are_joined_by_one_newline_and_never_start_with_one() {
    // Mutation pass 2026-12-17: `i > 0` in `Display for ResolveErrors` survived `==`, `<` and `>=`.
    let e = ResolveErrors(vec![
        ResolveError::BadSource { key: "a".into() },
        ResolveError::BadSource { key: "b".into() },
        ResolveError::BadSource { key: "c".into() },
    ]);
    let shown = e.to_string();
    assert!(!shown.starts_with('\n') && !shown.ends_with('\n'));
    assert_eq!(shown.lines().count(), 3);
    assert_eq!(shown.matches('\n').count(), 2);
}

#[test]
fn resolved_says_whether_it_holds_anything_and_lists_keys_only() {
    // Mutation pass 2026-12-17: `Resolved::is_empty` and `Debug for Resolved` survived being constants.
    let none = run("fake:ENTRY", &[("DEMO_TOKEN", "from-env")]).expect("env wins");
    assert!(
        none.is_empty(),
        "the environment answered; nothing was fetched"
    );
    let got = run("fake:ENTRY", &[]).expect("fetches");
    assert!(!got.is_empty());
    assert_eq!(got.keys().collect::<Vec<_>>(), ["api.token"]);
    let shown = format!("{got:?}");
    assert!(shown.contains("Resolved") && shown.contains("api.token"));
    assert!(!shown.contains(CANARY), "a secret value never shows");
}
