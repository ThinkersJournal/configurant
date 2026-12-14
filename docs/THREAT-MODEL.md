<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Threat note: what is trusted, and what is not

For someone deciding whether to depend on ConfigurAnt. It describes the code as it is; what it does not defend
against is stated as plainly as what it does. Report a vulnerability as `SECURITY.md` says.

| Input or part | Trust it needs |
|---|---|
| Schema and fragments (`configurant.toml`) | **Trusted, like source code** |
| Configuration file, environment values, command line | May be wrong or hostile in content |
| Modules, secret sources, the executor's `Host` | **Trusted code**, in your process |
| An `ExecPlan` | Whatever it runs, runs as you |
| Other processes of the same user | Not defended against |

## The schema is code

Do not load a schema or fragment from someone you would not take code from. Nothing in it is executed, but it decides
what the program reads and shows:

- `env = "..."` may name **any** environment variable. A value not marked `secret` that is bound to a variable holding
  a credential is read, and `explain`, errors and the front ends show it.
- `secret = true` is what turns redaction on. A schema that omits it gets no protection.
- A `source = "file:<name>"` or `"secretant:<name>"` reference picks which entry of the operator's store is read.
- `provider = "..."` hands that key's value to the module of that name, including a secret value.

A mounted library fragment is part of the schema: review it when you take or update the library. Its keys are placed
under the mount name, but its `env` and `source` entries have the effects above.

## Configuration file, environment and command line

These can be wrong or hostile in content. Unknown keys are errors, values are checked against the schema, and parse
errors give the parser's message and a line number without quoting the line (in a schema or fragment, an unknown field
or variant name is shown). Schema, fragment, configuration and
migration text over 1 MiB (`MAX_TEXT_BYTES`) is refused before parsing; `tests/known_bad_hostile.rs` drives mutated and
deeply nested text through load, migrate and the editor. That is a test over a fixed set of inputs, not a proof, and not
coverage-guided fuzzing.

Limits:

- The bound applies after the caller has read the text. Reading an enormous or never-ending file is the caller's
  concern (the `configurant` command reads the whole file).
- Error messages show non-secret values. A secret typed under a key that is not marked `secret`, or as an unknown key
  name, is not recognised as one and can be shown.
- Whoever can write the file or set the environment controls the program's settings. ConfigurAnt does not sign or
  authenticate either.

## Modules, sources and hosts

They are Rust code linked into your program, with everything your process can do. The module version check is for
compatibility, not safety. A module returns a `Plan` as data and a front end runs it only after confirmation; that
protects the user from surprises by a well-behaved module, not from a malicious one, which can simply act itself.

## Running a plan

`describe` writes nothing and `run` is bound to the hash the user was shown. Declared roots limit the paths of the
executor's own file and directory steps (links are resolved before use). They do **not** confine a `Run` step: a command
can do anything the user can, so show its argv and confirm it. A plan refuses the secret values it is told about
(`ExecPlan::new`); it cannot recognise one it was not given. The state file is trusted: whoever can edit it can make a
step look done and be skipped. A process that can change the filesystem during a run can race the path checks.

## Secrets

The promises are in `SECURITY.md`. Their limits: a secret is held in ordinary memory; the copy inside `Config` is not
wiped; what your own code does with a value you read is yours. On Windows the `file` source performs no permission
check ([SECRET-SOURCES.md](SECRET-SOURCES.md) section 4a).

## The same-user limit

Any process running as the same user can read what this process can: its environment, the configuration and secret
files, and potentially its memory. Redaction and file checks narrow where a secret is stored and shown; they are not
isolation. The browser wizard listens on loopback with a one-time token and checks `Host` and `Origin`
([BROWSER-WIZARD.md](BROWSER-WIZARD.md), including its known limit); that is a defence against other web pages and
casual local requests, not against hostile code already running as you.
