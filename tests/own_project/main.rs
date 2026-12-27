// SPDX-License-Identifier: MIT OR Apache-2.0
//! The README's "In your own project" code is built here, beside its schema (`tests/configurant.toml`),
//! so it cannot go stale. It is built and not run: it reads this process's environment and arguments.
use std::collections::BTreeMap;

use configurant::{Loader, Schema};

fn own_project() -> Result<(), Box<dyn std::error::Error>> {
    // README begin
    let schema = Schema::parse(include_str!("../configurant.toml"))?;
    let environment: BTreeMap<String, String> = std::env::vars_os()
        .filter_map(|(k, v)| Some((k.into_string().ok()?, v.into_string().ok()?)))
        .collect();
    let mut loader = Loader::new(&schema)
        .env(environment)
        .cli(std::env::args().skip(1).collect()); // without the program name; only the schema's flags
    if let Ok(text) = std::fs::read_to_string("app.toml") {
        loader = loader.file("app.toml", &text); // the file's text, not its path
    }
    let config = loader.build()?;
    let port: i64 = config.get("server.port")?;
    let token: String = config.get("api.token")?; // an error if API_TOKEN is not set
    let shown = config.value("api.token"); // an `Option<ConfigValue>` (`None` when no layer set the key): `Debug` and `Display` show `<redacted>` for a secret; `.expose()` gives the `Value`
    println!("{}", config.explain("server.port")?); // every layer, and which one won
    // README end
    let _ = (port, token, shown);
    Ok(())
}

/// The README block under "In your own project" in the given language.
fn readme_block(lang: &str) -> String {
    let readme = include_str!("../../README.md").replace(
        "
", "
",
    );
    let (_, section) = readme
        .split_once("## In your own project")
        .expect("the section");
    let section = section
        .split(
            "
## ",
        )
        .next()
        .expect("a section body");
    let (_, rest) = section
        .split_once(&format!(
            "```{lang}
"
        ))
        .expect("a block");
    rest.split_once("```").expect("block closes").0.to_owned()
}

#[test]
fn the_readme_code_is_the_code_built_here() {
    let _built: fn() -> Result<(), Box<dyn std::error::Error>> = own_project;
    let source = include_str!("main.rs").replace(
        "
", "
",
    );
    let (_, rest) = source
        .split_once(
            "    // README begin
",
        )
        .expect("begin");
    let (body, _) = rest
        .split_once(
            "    // README end
",
        )
        .expect("end");
    let body: String = body
        .lines()
        .map(|l| {
            format!(
                "{}
",
                l.strip_prefix("    ").unwrap_or(l)
            )
        })
        .collect();
    assert_eq!(readme_block("rust"), body, "README code drifted");
}

#[test]
fn the_readme_schema_is_the_schema_built_here_and_parses() {
    let file = include_str!("../configurant.toml").replace(
        "
", "
",
    );
    assert_eq!(readme_block("toml"), file, "README schema drifted");
    Schema::parse(&file).expect("the README schema parses");
}
