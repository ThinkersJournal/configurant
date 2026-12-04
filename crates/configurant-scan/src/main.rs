// SPDX-License-Identifier: MIT OR Apache-2.0
//! `configurant-scan <schema> --root <dir>`: list the environment variables a Rust, Python or TypeScript
//! project reads that its schema does not declare. Read-only unless `--accept` is given with `--write`.
#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};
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

/// The server to start and its arguments. The default server's own arguments apply when no
/// `--server-arg` is given and the command is that server, however its path is written.
fn server_command(lang: Language, server: Option<&str>, given: &[String]) -> (String, Vec<String>) {
    let (default, default_args): (&str, &[&str]) = match lang {
        Language::Python => ("pyright-langserver", &["--stdio"]),
        Language::TypeScript => ("typescript-language-server", &["--stdio"]),
        _ => ("rust-analyzer", &[]),
    };
    let command = server.unwrap_or(default);
    let is_default = Path::new(command)
        .file_stem()
        .is_some_and(|s| s.eq_ignore_ascii_case(default));
    let args = if given.is_empty() && is_default {
        default_args.iter().map(|a| (*a).to_owned()).collect()
    } else {
        given.to_vec()
    };
    (on_path(command), args)
}

/// Windows starts only `.exe` files by bare name, and npm installs `.cmd` shims: find the file on
/// `PATH`. A command with a directory, or one not found, is returned as given.
fn on_path(command: &str) -> String {
    if !cfg!(windows) || Path::new(command).components().count() != 1 {
        return command.to_owned();
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        // A relative entry would let the scanned project supply the program.
        .filter(|dir| dir.is_absolute())
        .flat_map(|dir| ["exe", "cmd"].map(|e| dir.join(format!("{command}.{e}"))))
        .find(|p| p.is_file())
        .and_then(|p| p.into_os_string().into_string().ok())
        .unwrap_or_else(|| command.to_owned())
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
    let (command, args) = server_command(cli.lang, cli.server.as_deref(), &cli.server_arg);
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
