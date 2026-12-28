# configurant-winacl

Windows only; empty on other systems. One function, `others_have_access(&File) -> io::Result<bool>`: whether an account other than
the file's owner, the current user, `SYSTEM` or `Administrators` may read, change or take over the open file, judged from the allow
entries of its access list. A file with no access list at all counts as open to everyone. It is the check behind the `file` secret
source of [ConfigurAnt](https://github.com/ThinkersJournal/configurant) on Windows, in a crate of its own so that
`configurant-secrets` can keep `#![forbid(unsafe_code)]`.

It does not work out effective access: a deny entry never excuses an allow entry.

Licensed under MIT OR Apache-2.0.
