kind: Redact source text in schema parse errors
---
A schema or fragment that fails to parse is now reported by message, line and column, without source text.
`span()` on the error inside `SchemaError::Parse` is now `None`.
