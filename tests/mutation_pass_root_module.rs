// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tests for the mutants of `src/module.rs` that the earlier tests did not catch (`docs/MUTATION.md`, PR 14):
//! what a module that implements only the required methods answers, and that `ChoiceList` plans nothing
//! for a value that did not change.

use configurant::Value;
use configurant::module::{Choice, ChoiceList, Module, Needs, Plan};

/// A module with only the required methods: every other answer is the trait's default.
struct Bare;

impl Module for Bare {
    fn name(&self) -> &str {
        "bare"
    }

    fn list_choices(&self, _needs: &Needs) -> Vec<Choice> {
        Vec::new()
    }

    fn validate(&self, _value: &Value) -> Result<(), String> {
        Ok(())
    }
}

#[test]
fn a_module_without_a_cross_key_rule_reports_no_key_at_fault() {
    let one = Value::String("a".to_owned());
    let two = Value::String("b".to_owned());
    assert!(Bare.validate_all(&[]).is_empty());
    assert!(
        Bare.validate_all(&[("one", &one), ("two", &two)])
            .is_empty()
    );
}

#[test]
fn a_choice_list_plans_nothing_for_a_value_that_did_not_change() {
    let list = ChoiceList::new(
        "store",
        vec![Choice::new("a", "first"), Choice::new("b", "second")],
    );
    let same = Value::String("a".to_owned());
    assert_eq!(list.on_change(&same, &same), Plan::default());
    let other = Value::String("b".to_owned());
    assert_eq!(list.on_change(&same, &other).actions.len(), 1);
}
