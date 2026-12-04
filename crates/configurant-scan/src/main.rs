// SPDX-License-Identifier: MIT OR Apache-2.0
//! `configurant-scan <schema> --root <dir>`: list the environment variables a Rust, Python or TypeScript
//! project reads that its schema does not declare. Read-only unless `--accept` is given with `--write`.
#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use clap::Parser;
use configurant::Schema;
use configurant_scan::lsp::LspResolver;
use configurant_scan::{Language, scan_lang};

#[derive(Parser)]
#[command(
    name = "configurant-scan",
    version,
    about = "Propose schema entries for the environment variables a project reads"
)]
struct Cli {
    /// The project's schema (`configurant.toml`).
    schema: PathBuf,
    /// The project to scan.
    #[arg(long, default_value = ".")]
    root: PathBuf,
    /// The project's language: rust, python or typescript (also JavaScript).
    #[arg(long, default_value = "rust")]
    lang: Language,
    /// The language server command (default: rust-analyzer, pyright-langserver or
    /// typescript-language-server).
    #[arg(long)]
    server: Option<String>,
    /// An argument for the language server command (repeatable).
    #[arg(long = "server-arg", value_name = "ARG", allow_hyphen_values = true)]
    server_arg: Vec<String>,
    /// How long the server may take to load the project and answer, in seconds.
    #[arg(long, default_value_t = 120)]
    wait: u64,
    /// Add the proposal for this environment variable to the schema text (repeatable). Prints the new
    /// schema; changes the file only with `--write`.
    #[arg(long = "accept", value_name = "ENV")]
    accept: Vec<String>,
    /// Write the `--accept` result over the schema (after saving `<schema>.bak`, which must not exist).
    #[arg(long, requires = "accept")]
    write: bool,
}

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("configurant-scan: {msg}");
    ExitCode::from(1)
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let text = match std::fs::read_to_string(&cli.schema) {
        Ok(t) => t,
        Err(e) => return fail(format!("cannot read {}: {e}", cli.schema.display())),
    };
    let schema = match Schema::parse(&text) {
        Ok(s) => s,
        Err(e) => return fail(format!("{}: {e}", cli.schema.display())),
    };
    let (command, mut args) = match (&cli.server, cli.lang) {
        (Some(s), _) => (s.clone(), Vec::new()),
        (None, Language::Python) => ("pyright-langserver".to_owned(), vec!["--stdio".to_owned()]),
        (None, Language::TypeScript) => (
            "typescript-language-server".to_owned(),
            vec!["--stdio".to_owned()],
        ),
        (None, _) => ("rust-analyzer".to_owned(), Vec::new()),
    };
    args.extend(cli.server_arg.iter().cloned());
    let mut server =
        match LspResolver::start(&command, &args, &cli.root, Duration::from_secs(cli.wait)) {
            Ok(s) => s,
            Err(e) => return fail(e),
        };
    let found = match scan_lang(&cli.root, &schema, &mut server, cli.lang) {
        Ok(p) => p,
        Err(e) => return fail(e),
    };
    drop(server);
    if cli.accept.is_empty() {
        print!("{}", found.report());
        // 2: the list may be incomplete, so a script must not take it as "nothing to add".
        return ExitCode::from(if found.is_partial() { 2 } else { 0 });
    }
    let new_text = match found.accept(&text, &cli.accept) {
        Ok(t) => t,
        Err(e) => return fail(e),
    };
    if !cli.write {
        print!("{new_text}");
        return ExitCode::SUCCESS;
    }
    if let Err(e) = configurant::edit::save_with_backup(&cli.schema, &text, &new_text) {
        return fail(e);
    }
    eprintln!(
        "wrote {} (previous text in {}.bak)",
        cli.schema.display(),
        cli.schema.display()
    );
    ExitCode::SUCCESS
}
