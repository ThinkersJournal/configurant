kind: **BREAKING**: PersistAnt 0.19; a database URL with no TLS mode now requires TLS
---
The `persistant` requirement moves from 0.17.1 to 0.19. Its types are part of `configurant::persistant`'s public API,
so code that names them must use 0.19 too.

**Behaviour change for applications that enable a SQL registry feature of `persistant`:** a connection string that
names no TLS mode now requires TLS, and a server without TLS is refused. To keep a plain connection, write
`?sslmode=disable` (MySQL and MariaDB: `?ssl-mode=DISABLED`). Requiring TLS does not check the server's certificate;
use `sslmode=verify-full` (`ssl-mode=VERIFY_IDENTITY`) over an untrusted network. Details: PersistAnt's 0.19.0
changelog entry.

configurant itself enables only `persistant`'s base `registry` feature and its tests open no database server.
