# Architecture

```mermaid
flowchart LR
    browser["Browser<br/>pages and forms"]

    subgraph fly["Fly server"]
        subgraph gnawex["GNAWEX server"]
            web["web server<br/>pages, forms, sessions"]
            limits["rate limits<br/>in memory"]
        end
        sqlite[("SQLite<br/>on a Fly volume")]
    end

    browser <-- HTTPS --> web
    web <-- "reads, writes" --> sqlite
```

I deliberately kept the architecture simple. MouseHunt only has 10.000 players and maybe 14.000 players during popular game events. It doesn't really need a highly available setup. This keeps deployments very simple.
### Pros
- It's simpler and easier to deploy. Fewer dependencies needed. 
- No client + server model to think about.
- It's faster since browsers render HTML very well.
- No hydration issues!
- Easy to backup
### Cons
- Single point of failure in pretty much every aspect. There can only be one node (for now) that has the server so if the server dies, it all dies. Same with the database, rate limiter, etc.
- The moment more complex user interactions are needed, it's still possible to use TS/JS but it can get a bit awkward depending on how complex it is.
- Writes _can_ still overwhelm the project. There are optimizations in place like with batching session refreshes into one txn.
## Potential Improvements
### Scaling Reads
If read operations need to scale better then for the reads on market data, read-only server nodes can be created with DB replicas of the primary SQLite DB. 

```mermaid
flowchart LR
    browser["Browser"]
    proxy["Fly proxy"]

    subgraph primary["Primary node"]
        pweb["GNAWEX server<br/>reads, writes"]
        pdb[("SQLite<br/>primary")]
    end

    subgraph replicas[" "]
    direction TB
        subgraph replica2["Read-only node 2"]
            r2web["GNAWEX server<br/>reads"]
            r2db[("SQLite<br/>replica")]
        end

        subgraph replica1["Read-only node 1"]
            r1web["GNAWEX server<br/>reads"]
            r1db[("SQLite<br/>replica")]
        end
    end

    browser <-- HTTPS --> proxy
    proxy <-- POST --> pweb
    proxy <-- GET --> r2web
    proxy <-- GET --> r1web

    pweb <-- "reads, writes" --> pdb
    r2web <-- reads --> r2db
    r1web <-- reads --> r1db

    pdb -.-> r2db
    pdb -.-> r1db
    primary ~~~ replicas

    style replicas fill:none,stroke:none
```
This would require some restructuring as each node may potentially refresh a session which is still an UPDATE. So somehow there needs to be some queue like PubSub that dispatches session refresh events for the primary to receive and actually refresh the session.

```mermaid
sequenceDiagram
    participant B as Browser
    participant R as Read-only node
    participant RDB as SQLite replica
    participant Q as PubSub
    participant P as Primary node
    participant PDB as SQLite primary

    B->>R: GET with session cookie
    R->>RDB: look up session
    RDB-->>R: session, older than a day
    R--)Q: publish "refresh session" event
    R-->>B: page
    Q--)P: deliver refresh events
    P->>PDB: UPDATE session (batched)
    PDB--)RDB: replicate new expires_at
```
### Scaling writes
There are a few optimizations on how to scale writes better but it depends on the kind of write operation.
#### User sessions
If user sessions (create/refresh) end up hogging the write connection the most despite the batching, then the session table can be sharded into its own DB.

```mermaid
flowchart LR
    subgraph server["GNAWEX server"]
        market["orders, trades, disputes"]
        auth["sign up, log in, log out"]
        refresh["session refresh worker<br/>batched every 500ms"]
    end

    app[("app.db")]
    sessions[("sessions.db<br/>session table")]

    market -- writes --> app
    auth -- writes --> app
    auth -- writes --> sessions
    refresh -- writes --> sessions
```
#### Orders and trades
If order creation and trade creation/management end up being expensive operations, then the DB can be sharded by items orders + trades.

```mermaid
flowchart LR
    subgraph server["GNAWEX server"]
        place["place order<br/>item 42"]
        mine["my orders, my trades"]
    end

    app[("app.db<br/>user, item")]
    sessions[("sessions.db<br/>session table")]

    subgraph items["One DB per item"]
        i7[("items/7.db<br/>order, trade, dispute")]
        i42[("items/42.db<br/>order, trade, dispute")]
        i99[("items/99.db<br/>order, trade, dispute")]
    end

    place --> i42
    mine -. "query each item, merge" .-> i7
    mine -.-> i42
    mine -.-> i99

    server --> app
    server --> sessions
```
But this also means that certain operations like the orders and trades page get expensive since the user's stuff are now scattered across different item DB shards. So maybe having some kind of warehouse DB would also fix to keep a bookmark of all the trades, and this can be updated independently.

#### Or just use Postgres
Well if it's necessary to scale the number of nodes that can both do read and writes, the more obvious solution is to just use Postgres. But for MouseHunt's number of active players, it's not likely to be necessary.