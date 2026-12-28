// SPDX-License-Identifier: MIT OR Apache-2.0
//! `configurant`: check a schema, print its help, explain where a value comes from, or set one.
#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use configurant::edit::Session;
use configurant::{Loader, Modules, Schema};

#[derive(Parser)]
#[command(name = "configurant", version, about = "Schema-first configuration")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Parse a schema and check it against itself.
    Check { schema: PathBuf },
    /// Print the help text a schema describes (secrets never shown). Named `describe` because clap owns `help`.
    Describe { schema: PathBuf },
    /// Load the configuration and explain where one value came from.
    Explain {
        schema: PathBuf,
        key: String,
        /// A configuration file to layer over the defaults.
        #[arg(long)]
        file: Option<PathBuf>,
        /// The application's own arguments, after `--`.
        #[arg(last = true)]
        app_args: Vec<String>,
    },
    /// Print the resolved non-secret values as a host's settings block: `--format env`, `wrangler` (a
    /// `[vars]` table) or `compose` (an `environment:` mapping). A secret is named, never printed: only its
    /// variable and its source reference. Reads the schema defaults and `--file`; add `--from-env` to layer
    /// this process's environment too. Writes nothing.
    Project {
        schema: PathBuf,
        #[arg(long)]
        format: String,
        /// A configuration file to layer over the defaults.
        #[arg(long)]
        file: Option<PathBuf>,
        /// Also layer this process's environment (a required secret must then be set in it).
        #[arg(long)]
        from_env: bool,
    },
    /// Print the schema as a JSON Schema for the configuration file, so an editor can complete keys and check
    /// types (secrets are left out). Writes nothing else.
    JsonSchema { schema: PathBuf },
    /// Find the places in Rust source (a directory, e.g. `src`) that ask for a key the schema does not
    /// define. Exits 1 if there are any. Writes nothing.
    Keys { schema: PathBuf, dir: PathBuf },
    /// Set values in a configuration file, checked as the terminal and window programs check them. Prints the
    /// new text; changes the file only with `--write`, which first saves `<file>.bak`. A secret is refused.
    Set {
        schema: PathBuf,
        /// The configuration file; a missing one is created.
        file: PathBuf,
        /// What to set, as `KEY=VALUE`.
        #[arg(required = true, value_name = "KEY=VALUE")]
        values: Vec<String>,
        /// Write the result over the file (after saving `<file>.bak`, which must not exist).
        #[arg(long)]
        write: bool,
        /// A library's schema fragment mounted into the schema, as `NAME=FILE` (repeatable).
        #[arg(long = "mount", value_name = "NAME=FILE")]
        mounts: Vec<String>,
    },
    /// Carry a configuration file to the schema's config version (or back, with `--to`). Prints the
    /// migrated text; changes the file only with `--write`, which first saves `<file>.bak`.
    Migrate {
        schema: PathBuf,
        file: PathBuf,
        /// The version of a file that has no `config_version` of its own.
        #[arg(long)]
        from: Option<u32>,
        /// Carry the file back down to this version instead.
        #[arg(long, conflicts_with = "from")]
        to: Option<u32>,
        /// Carry one mounted library's options back down to its config version, as `NAME=VERSION` (with
        /// `--mount NAME=FILE`). The application's own version is not touched.
        #[arg(long = "mount-to", value_name = "NAME=VERSION", conflicts_with_all = ["from", "to"])]
        mount_to: Option<String>,
        /// Write the result over the file (after saving `<file>.bak`, which must not exist).
        #[arg(long)]
        write: bool,
        /// A library's schema fragment mounted into the schema, as `NAME=FILE` (repeatable), so its options
        /// are carried to the fragment's own config version too.
        #[arg(long = "mount", value_name = "NAME=FILE")]
        mounts: Vec<String>,
    },
    /// Copy the data of one PersistAnt backend into another and read the copy back (the same copy the TUI
    /// and GUI run). Changes neither the source nor any configuration file: edit the file yourself after
    /// it succeeds. Only the backends this build offers (`memory`, `fs`) are available.
    #[cfg(feature = "persistant-blocking")]
    Transfer {
        /// The backend id to copy from.
        #[arg(long)]
        from: String,
        /// The backend id to copy into.
        #[arg(long)]
        to: String,
        /// Where a backend opens from: `<backend id>=<path>` or `<backend id>=env:NAME` (the variable that
        /// holds a connection URL; a URL itself is refused). Repeatable; `memory` needs none.
        #[arg(long = "endpoint", value_name = "ID=ANSWER")]
        endpoint: Vec<String>,
        /// A capability the target backend must have, e.g. `kv.ttl` (repeatable).
        #[arg(long = "require", value_name = "CAPABILITY")]
        require: Vec<String>,
        /// A capability that matters, most important first (repeatable).
        #[arg(long = "prefer", value_name = "CAPABILITY")]
        prefer: Vec<String>,
        /// The lowest durability the target backend may have.
        #[arg(long, value_enum, default_value = "process")]
        min_durability: MinDurability,
    },
}

#[cfg(feature = "persistant-blocking")]
#[derive(Clone, Copy, clap::ValueEnum)]
enum MinDurability {
    Volatile,
    Process,
    Machine,
}

/// `configurant transfer`: the endpoints are checked before anything opens, and no answer is echoed (it may
/// be a URL typed by mistake).
#[cfg(feature = "persistant-blocking")]
fn transfer(
    from: &str,
    to: &str,
    endpoint: &[String],
    needs: configurant::Needs,
    min: MinDurability,
) -> Result<String, String> {
    use configurant::persistant::{
        Durability, PersistantModule, TransferEnd, TransferOptions, TransferPhase, parse_endpoint,
    };

    let module = PersistantModule::new().min_durability(match min {
        MinDurability::Volatile => Durability::Volatile,
        MinDurability::Process => Durability::Process,
        MinDurability::Machine => Durability::Machine,
    });
    let mut answers = BTreeMap::new();
    for item in endpoint {
        let Some((id, answer)) = item.split_once('=') else {
            return Err("--endpoint wants ID=ANSWER".to_owned());
        };
        if id != from && id != to {
            return Err(format!(
                "--endpoint: backend `{id}` is neither the source nor the target"
            ));
        }
        answers.insert(id.to_owned(), answer.to_owned());
    }
    let mut end = |id: &str| -> Result<TransferEnd, String> {
        let spec = module
            .endpoint_spec(id)
            .ok_or_else(|| format!("backend `{id}` is not offered by this build"))?;
        let answer = answers.remove(id).unwrap_or_default();
        let endpoint = parse_endpoint(&answer, &spec)
            .map_err(|e| format!("endpoint for `{id}` (--endpoint {id}=...): {e}"))?;
        Ok(TransferEnd::new(id, endpoint))
    };
    let (src, dst) = (end(from)?, end(to)?);
    let mut phase = None;
    let report = module
        .transfer_blocking_with_progress(
            &src,
            &dst,
            &needs,
            &TransferOptions::default().count_first(true),
            &mut |p| {
                if phase != Some(p.phase) {
                    phase = Some(p.phase);
                    match p.phase {
                        TransferPhase::Copy => eprintln!("copying..."),
                        TransferPhase::Verify => eprintln!("checking the copy..."),
                        _ => {}
                    }
                }
            },
        )
        .map_err(|e| e.to_string())?;
    Ok(format!(
        "{report}\nthe source and every configuration file are unchanged; point the configuration at `{to}` yourself"
    ))
}

fn migrate(
    schema: &PathBuf,
    file: &PathBuf,
    from: Option<u32>,
    to: Option<u32>,
    mount_to: Option<&str>,
    write: bool,
    mounts: &[String],
) -> Result<(), String> {
    let s = load_schema_with(schema, mounts)?;
    let text = std::fs::read_to_string(file)
        .map_err(|e| format!("cannot read {}: {e}", file.display()))?;
    let result = match (mount_to, to) {
        (Some(spec), _) => {
            let (name, version) = spec
                .split_once('=')
                .and_then(|(n, v)| Some((n, v.parse::<u32>().ok()?)))
                .ok_or("--mount-to needs NAME=VERSION, with a whole number")?;
            s.migrate_mount_back(&text, name, version)
        }
        (None, Some(to)) => s.migrate_back(&text, to),
        (None, None) => s.migrate(&text, from),
    }
    .map_err(|e| format!("{}: {e}", file.display()))?;
    for c in &result.changes {
        eprintln!("{c}");
    }
    if !write {
        print!("{}", result.text);
        return Ok(());
    }
    configurant::edit::save_with_backup(file, &text, &result.text)?;
    let mut bak = file.clone().into_os_string();
    bak.push(".bak");
    let bak = PathBuf::from(bak);
    eprintln!(
        "{}: config version {} -> {} (original saved as {})",
        file.display(),
        result.from,
        result.to,
        bak.display()
    );
    Ok(())
}

/// `configurant set`. No argument is echoed unless it is the key of a `KEY=VALUE` pair, since a bare one
/// may be a secret typed by mistake.
fn set(
    schema: &PathBuf,
    file: &PathBuf,
    values: &[String],
    write: bool,
    mounts: &[String],
) -> Result<(), String> {
    let s = load_schema_with(schema, mounts)?;
    let existing = match std::fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("cannot read {}: {e}", file.display())),
    };
    let mut pairs: Vec<(&str, &str)> = Vec::new();
    for (i, item) in values.iter().enumerate() {
        let Some((key, value)) = item.split_once('=') else {
            return Err(format!("value {} is not KEY=VALUE", i + 1));
        };
        if pairs.iter().any(|(k, _)| *k == key) {
            return Err(format!("`{key}` is given twice"));
        }
        pairs.push((key, value));
    }

    #[allow(unused_mut)]
    let mut modules = Modules::new();
    #[cfg(feature = "persistant-blocking")]
    modules
        .register(Box::new(configurant::persistant::PersistantModule::new()))
        .map_err(|e| e.to_string())?;

    let load = |env: BTreeMap<String, String>| {
        Loader::new(&s)
            .modules(&modules)
            .file(&file.display().to_string(), &existing)
            .env(env)
            .build()
    };
    let env: BTreeMap<String, String> = std::env::vars().collect();
    // The variables of the keys being set are left out: the comparison is with what the file says, so a
    // variable that already holds the new value does not stop the file from getting it.
    let overriding: Vec<&str> = pairs
        .iter()
        .filter_map(|(k, _)| s.get(k).filter(|d| !d.secret)?.env.as_deref())
        .filter(|name| env.contains_key(*name))
        .collect();
    let mut without = env.clone();
    without.retain(|name, _| !overriding.contains(&name.as_str()));
    // A required value that only a variable supplies cannot load without it.
    let config = load(without)
        .or_else(|_| load(env))
        .map_err(|e| e.to_string())?;

    let mut session = Session::new(&config, Some(&modules));
    for (key, value) in &pairs {
        session.stage(key, value).map_err(|e| e.to_string())?;
    }
    let review = session.review();
    for name in &overriding {
        eprintln!("note: {name} is set here and overrides the file");
    }
    if review.is_empty() {
        eprintln!("nothing to change: the values are already in force");
        return Ok(());
    }
    for c in review.changes() {
        let from = c.from.as_deref().unwrap_or("unset");
        eprintln!("{}: {from} -> {}", c.key, c.to);
    }
    for key in review.restart_needed() {
        eprintln!("{key}: needs a restart");
    }
    for action in &review.plan().actions {
        eprintln!("not done, do it yourself: {}", action.description);
    }
    let text = review
        .confirm()
        .file_text(&existing)
        .map_err(|e| format!("{}: {e}", file.display()))?;
    if !write {
        print!("{text}");
        return Ok(());
    }
    configurant::edit::save_with_backup(file, &existing, &text)
}

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("configurant: {msg}");
    ExitCode::from(2)
}

fn load_schema(path: &PathBuf) -> Result<Schema, String> {
    load_schema_with(path, &[])
}

/// The schema with each `NAME=FILE` fragment mounted under NAME.
fn load_schema_with(path: &PathBuf, mounts: &[String]) -> Result<Schema, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let mut parsed = Vec::new();
    for m in mounts {
        let (name, file) = m
            .split_once('=')
            .filter(|(n, f)| !n.is_empty() && !f.is_empty())
            .ok_or_else(|| format!("--mount `{m}` must be NAME=FILE"))?;
        let fragment =
            std::fs::read_to_string(file).map_err(|e| format!("cannot read {file}: {e}"))?;
        parsed.push(configurant::Mount::new(name, &fragment));
    }
    Schema::parse_with(&text, &parsed).map_err(|e| format!("{}: {e}", path.display()))
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Check { schema } => match load_schema(&schema) {
            Ok(s) => {
                println!(
                    "schema `{}` {} is valid: {} values",
                    s.project.name,
                    s.project.version,
                    s.values().len()
                );
                // This binary has no secret source built in; say which ones the schema names.
                for d in s.values().iter().filter(|d| d.source.is_some()) {
                    println!(
                        "  `{}` names secret source `{}`: not built into this binary, so it comes only from the environment here",
                        d.key,
                        d.source.as_deref().unwrap_or_default()
                    );
                }
                ExitCode::SUCCESS
            }
            Err(e) => fail(e),
        },
        Command::JsonSchema { schema } => match load_schema(&schema) {
            Ok(s) => {
                print!("{}", s.json_schema());
                ExitCode::SUCCESS
            }
            Err(e) => fail(e),
        },
        Command::Project {
            schema,
            format,
            file,
            from_env,
        } => {
            let Some(fmt) = configurant::HostFormat::parse(&format) else {
                return fail(format!(
                    "unknown format `{format}`: expected env, wrangler or compose"
                ));
            };
            let s = match load_schema(&schema) {
                Ok(s) => s,
                Err(e) => return fail(e),
            };
            let mut loader = Loader::new(&s);
            if from_env {
                loader = loader.env(std::env::vars().collect::<BTreeMap<_, _>>());
            }
            if let Some(path) = file {
                match std::fs::read_to_string(&path) {
                    Ok(text) => loader = loader.file(&path.display().to_string(), &text),
                    Err(e) => return fail(format!("cannot read {}: {e}", path.display())),
                }
            }
            match loader.build() {
                Ok(c) => {
                    print!("{}", c.project().render(fmt));
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        Command::Keys { schema, dir } => {
            let s = match load_schema(&schema) {
                Ok(s) => s,
                Err(e) => return fail(e),
            };
            match configurant::keycheck::check_dir(&s, &dir) {
                Ok(r) if r.unknown.is_empty() => {
                    println!(
                        "{} key(s) asked for, all in the schema ({} computed name(s) not checked)",
                        r.checked, r.dynamic
                    );
                    ExitCode::SUCCESS
                }
                Ok(r) => {
                    print!("{}", r.render());
                    println!("{} unknown key(s)", r.unknown.len());
                    ExitCode::from(1)
                }
                Err(e) => fail(e),
            }
        }
        Command::Describe { schema } => match load_schema(&schema) {
            Ok(s) => {
                print!("{}", s.help());
                ExitCode::SUCCESS
            }
            Err(e) => fail(e),
        },
        Command::Set {
            schema,
            file,
            values,
            write,
            mounts,
        } => match set(&schema, &file, &values, write, &mounts) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => fail(e),
        },
        Command::Migrate {
            schema,
            file,
            from,
            to,
            write,
            mounts,
            mount_to,
        } => match migrate(
            &schema,
            &file,
            from,
            to,
            mount_to.as_deref(),
            write,
            &mounts,
        ) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => fail(e),
        },
        #[cfg(feature = "persistant-blocking")]
        Command::Transfer {
            from,
            to,
            endpoint,
            require,
            prefer,
            min_durability,
        } => {
            let needs = configurant::Needs {
                required: require,
                order: prefer,
            };
            match transfer(&from, &to, &endpoint, needs, min_durability) {
                Ok(msg) => {
                    println!("{msg}");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        Command::Explain {
            schema,
            key,
            file,
            app_args,
        } => {
            let s = match load_schema(&schema) {
                Ok(s) => s,
                Err(e) => return fail(e),
            };
            let mut loader = Loader::new(&s)
                .env(std::env::vars().collect::<BTreeMap<_, _>>())
                .cli(app_args);
            if let Some(path) = file {
                match std::fs::read_to_string(&path) {
                    Ok(text) => loader = loader.file(&path.display().to_string(), &text),
                    Err(e) => return fail(format!("cannot read {}: {e}", path.display())),
                }
            }
            let cfg = match loader.build() {
                Ok(c) => c,
                Err(e) => return fail(e),
            };
            match cfg.explain(&key) {
                Ok(x) => {
                    println!("{x}");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
    }
}
