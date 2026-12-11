# Adoption offers (ROADMAP row 12)

Each patch is offered to the owning lane, which decides whether to merge it. Apply with `git apply <file>`.
Neither adds a version number or a changelog fragment: those are the owner's.

| Patch | Against | What it does | Run on 2026-12-04 |
|---|---|---|---|
| `synapsed-ports.patch` | ThinkersJournal/synapse f2c462a1 | `listen.addr` gets `provider = "ports"` (port 0 and low ports still accepted), so a bad address is refused at load, naming the key | `cargo test -p synapsed --test settings`: 14 passed |
| `antspawn-configurant.patch` | ThinkersJournal/antspawn 7b67676 | `configurant` 0.5.33 to 0.8.11, no source change | `cargo test --lib config_file`: 7 passed (the rest of the suite was not run) |
| `webhostant-fragment.patch` | ThinkersJournal/WebHostAnt 3ed35f2 | ROADMAP row 24: `CONFIGURANT_FRAGMENT` (health path, wait times, Cloudflare and Render options; no secrets) behind the existing `configurant` feature; `configurant` 0.7.2 to 0.8.11 | `cargo test --features configurant --lib configurant_source`: 8 passed (the rest of the suite was not run) |

## Status, read 2026-12-11

All three offers are taken up, so the patches above are kept as a record and are not to be applied.

| Offer | State | Read from |
|---|---|---|
| WebHostAnt fragment | adopted: WebHostAnt #72 merged 2026-12-04 | GitHub |
| `synapsed` ports | adopted: synapse #400 merged 2026-12-06; main 25aa079 registers `Ports` | GitHub |
| AntSpawn version bump | superseded: main c571a8d has `configurant = "0.11.3"` | GitHub |

Scan and the lanes' tooling: `configurant-scan --lang python` over a copy of the 32 `.py` files in the tools folder
proposed 7 environment variables from 8 candidate reads, and reported itself partial for the eighth. So it covers
their environment reads. It does not cover their JSON registries or the shell scripts.

Lanes' tooling: no patch. The `C:\Projects\tools` registries are read by Python scripts, and ConfigurAnt has no
Python binding. `lane-restart`'s own config is a three-field JSON file; ConfigurAnt reads TOML, so adopting it
would change the file format.
