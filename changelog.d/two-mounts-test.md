kind: Tests: two mounts of one fragment
---
Adds `two_mounts_of_one_fragment_load_independently_and_keep_secrets_apart` to `tests/known_bad_fragments.rs`, closing the known gap that two mounts of one fragment under two names were only checked at parse time. It loads both mounts: each reads only its own derived env var and flag, the untouched mount keeps its own default, a secret set on one mount is absent from the other and never appears in `explain`, `Debug` or `help`. No library code changed. Not yet shown to bite by mutation.
