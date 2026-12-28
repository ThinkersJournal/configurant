// SPDX-License-Identifier: MIT OR Apache-2.0
//! `configurant-tui <schema> --file <config.toml>`: edit a configuration file in the terminal.
#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::mpsc;
use std::time::Duration;

use clap::{Parser, ValueEnum};
use configurant::edit::Session;
use configurant::persistant::Durability;
use configurant::{Modules, Needs};
#[cfg(feature = "scan")]
use configurant_tui::ScanSetup;
use configurant_tui::{App, Effect, TransferSetup, launch};
use ratatui::crossterm::event;

#[derive(Clone, Copy, ValueEnum)]
enum MinDurability {
    Volatile,
    Process,
    Machine,
}

#[derive(Parser)]
#[command(
    name = "configurant-tui",
    version,
    about = "Edit a configuration file against its schema"
)]
struct Cli {
    schema: PathBuf,
    /// The configuration file to edit (created if absent).
    #[arg(long)]
    file: PathBuf,
    /// A library's schema fragment mounted into the schema, as `NAME=FILE` (repeatable).
    #[arg(long = "mount", value_name = "NAME=FILE")]
    mounts: Vec<String>,
    /// A capability the chosen PersistAnt backend must have, e.g. `kv.ttl` (repeatable).
    #[arg(long = "require", value_name = "CAPABILITY")]
    require: Vec<String>,
    /// A capability that matters, most important first (repeatable); it orders the choices.
    #[arg(long = "prefer", value_name = "CAPABILITY")]
    prefer: Vec<String>,
    /// The lowest durability a listed backend may have.
    #[arg(long, value_enum, default_value = "process")]
    min_durability: MinDurability,
    /// Answer a transfer's endpoint question up front: `<backend id>=<path>` or `<backend id>=env:NAME`
    /// (the variable that holds a connection URL; a URL itself is refused). Repeatable.
    #[arg(long = "endpoint", value_name = "ID=ANSWER")]
    endpoint: Vec<String>,
    /// Offer "Add from scan" (key `a`): the Rust project whose environment reads become schema proposals.
    #[cfg(feature = "scan")]
    #[arg(long, value_name = "DIR")]
    scan: Option<PathBuf>,
    /// The language server command for `--scan`.
    #[cfg(feature = "scan")]
    #[arg(long, default_value = "rust-analyzer")]
    scan_server: String,
    /// How long the server may take to load the project and answer, in seconds.
    #[cfg(feature = "scan")]
    #[arg(long, default_value_t = 120)]
    scan_wait: u64,
}

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("configurant-tui: {msg}");
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let schema_text = match std::fs::read_to_string(&cli.schema) {
        Ok(t) => t,
        Err(e) => return fail(format!("cannot read {}: {e}", cli.schema.display())),
    };
    let schema = match launch::schema(&schema_text, &cli.mounts) {
        Ok(s) => s,
        Err(e) => return fail(format!("{}: {e}", cli.schema.display())),
    };
    let existing = match std::fs::read_to_string(&cli.file) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return fail(format!("cannot read {}: {e}", cli.file.display())),
    };

    let needs = Needs {
        required: cli.require.clone(),
        order: cli.prefer.clone(),
    };
    let module = launch::persistant_module(
        match cli.min_durability {
            MinDurability::Volatile => Durability::Volatile,
            MinDurability::Process => Durability::Process,
            MinDurability::Machine => Durability::Machine,
        },
        &needs,
    );
    let endpoints = match launch::endpoint_answers(&module, &cli.endpoint) {
        Ok(e) => e,
        Err(e) => return fail(e),
    };
    let mut modules = Modules::new();
    if let Err(e) = modules.register(Box::new(module.clone())) {
        return fail(e);
    }

    let (config, due) = match launch::load(
        &schema,
        &modules,
        &cli.file.display().to_string(),
        &existing,
        &std::env::vars().collect::<BTreeMap<_, _>>(),
    ) {
        Ok(c) => c,
        Err(e) => return fail(e),
    };
    let mut app = App::new(Session::new(&config, Some(&modules))).with_transfer(TransferSetup {
        module,
        needs,
        endpoints,
    });
    app = app.with_file_text(existing.clone());
    if due {
        app = match app.with_migration_due() {
            Ok(a) => a,
            Err(e) => return fail(e),
        };
    }
    #[cfg(feature = "scan")]
    if let Some(root) = &cli.scan {
        app = app.with_scan(ScanSetup {
            schema_path: cli.schema.clone(),
            schema_text: schema_text.clone(),
            root: root.clone(),
            server: cli.scan_server.clone(),
            wait: Duration::from_secs(cli.scan_wait),
        });
    }
    let (tx, rx) = mpsc::channel();
    #[cfg(feature = "scan")]
    let (scan_tx, scan_rx) = mpsc::channel();
    let mut terminal = ratatui::init();
    let outcome = loop {
        if let Err(e) = terminal.draw(|f| app.draw(f)) {
            break Err(e.to_string());
        }
        let mut effect = Effect::None;
        match event::poll(Duration::from_millis(100)) {
            Ok(true) => match event::read() {
                Ok(event::Event::Key(key)) => effect = app.handle_key(key),
                Ok(_) => {}
                Err(e) => break Err(e.to_string()),
            },
            Ok(false) => {}
            Err(e) => break Err(e.to_string()),
        }
        app.tick();
        if let Ok(result) = rx.try_recv() {
            effect = app.transferred(result);
        }
        #[cfg(feature = "scan")]
        if let Ok(result) = scan_rx.try_recv() {
            app.scanned(result);
        }
        match effect {
            Effect::None => {}
            Effect::Quit => break Ok(()),
            Effect::Write(confirmed) => {
                let result = launch::write(&cli.file, &existing, &confirmed);
                app.wrote(result, &confirmed);
            }
            Effect::Migrate(text) => {
                let result = configurant::edit::save_with_backup(&cli.file, &existing, &text);
                app.migrated(result);
            }
            #[cfg(feature = "scan")]
            Effect::Scan(job) => {
                // The server loads the project here, off the screen's thread, so the spinner keeps turning.
                let scan_tx = scan_tx.clone();
                std::thread::spawn(move || {
                    let _ = scan_tx.send(job.run());
                });
            }
            #[cfg(feature = "scan")]
            Effect::WriteSchema(text) => {
                let result = configurant::edit::save_with_backup(&cli.schema, &schema_text, &text);
                app.schema_written(result);
            }
            Effect::Transfer(job) => {
                // The copy runs here, off the screen's thread, so the spinner keeps turning.
                let tx = tx.clone();
                std::thread::spawn(move || {
                    let _ = tx.send(job.run());
                });
            }
        }
    };
    ratatui::restore();
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => fail(e),
    }
}
