// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mutation pass 2026-12-18, `src/persistant/transfer.rs` (`docs/MUTATION.md`): how a transfer end shows in `Debug` (the kind, never
//! the address), the page size's floor, and a job's two backend ids.
#![cfg(feature = "persistant-blocking")]

use configurant::Needs;
use configurant::persistant::{
    Durability, Endpoint, PersistantModule, TransferEnd, TransferJob, TransferOptions,
};

#[test]
fn a_transfer_end_shows_its_backend_and_the_kind_of_endpoint_only() {
    let none = format!("{:?}", TransferEnd::new("memory", Endpoint::None));
    assert!(none.contains("\"memory\"") && none.contains("\"none\""));
    let dir = std::env::temp_dir().join("configurant-mp-transfer-debug-path");
    let path = format!("{:?}", TransferEnd::new("fs", Endpoint::path(&dir)));
    assert!(path.contains("\"fs\"") && path.contains("\"path\""));
    assert!(
        !path.contains("configurant-mp-transfer-debug-path"),
        "the address is not shown"
    );
}

#[test]
fn the_page_size_is_what_was_set_and_never_below_one() {
    assert_eq!(TransferOptions::default().page_size, 256);
    assert_eq!(TransferOptions::default().page_size(7).page_size, 7);
    assert_eq!(TransferOptions::default().page_size(0).page_size, 1);
}

#[test]
fn a_job_names_its_source_and_its_target() {
    let job = TransferJob::new(
        PersistantModule::new().min_durability(Durability::Volatile),
        TransferEnd::new("fs", Endpoint::None),
        TransferEnd::new("memory", Endpoint::None),
        Needs::default(),
        TransferOptions::default(),
    );
    assert_eq!(job.from_id(), "fs");
    assert_eq!(job.to_id(), "memory");
}
