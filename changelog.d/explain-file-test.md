kind: test: `configurant explain --file`
---
A test runs `explain --file`: the file layers above the default and below the environment, and a secret written in the file is refused without being echoed. Checked by dropping the file load in `explain`: the test fails.
