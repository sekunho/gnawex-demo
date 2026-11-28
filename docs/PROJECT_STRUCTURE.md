# Project structure

```mermaid
flowchart LR
    bin["bin/server"] --> server
    server --> auth
    server --> market
    server --> html
    market --> auth
    market --> html
    market --> model
    market --> database
    auth --> user
    auth --> html
    auth --> model
    user --> model
    html --> model
    html --> database
    server --> su_auth
    server --> su_sqlite
    market --> su_axum
    auth --> su_axum
    auth --> su_auth
    user --> su_auth
    user --> su_sqlite
    market --> su_sqlite
```

## Database File Structure

```
gnawex-demo/
├── sqitch.conf
├── migrations.db
├── datafixes.db
└── sql/
    ├── migrations/
    │   ├── sqitch.plan
    │   ├── deploy/
    │   │   └── 20260101120000_add_foo.sql
    │   ├── revert/
    │   │   └── 20260101120000_add_foo.sql
    │   └── verify/
    │       └── 20260101120000_add_foo.sql
    ├── datafixes/
    │   ├── sqitch.plan
    │   ├── deploy/
    │   │   └── 20260102120000_seed_foo.sql
    │   ├── revert/
    │   │   └── 20260102120000_seed_foo.sql
    │   └── verify/
    │       └── 20260102120000_seed_foo.sql
    └── dev/
        └── seed.sql
```

