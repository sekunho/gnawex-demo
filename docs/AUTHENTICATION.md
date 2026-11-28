# Authentication

The authentication is mostly powered by `su_auth` (https://github.com/sekunho/pkg/tree/main/su_auth) which provides the `AuthnBackend` trait and other convenient things such as the `AuthHandle` and other session middlewares.

For this project, it implemented the `AuthnBackend` trait with an `SqliteBackend` since SQLite is used as the only data storage for...everything. Well, besides the rate limit stuff cause that's done in-memory.

```mermaid
sequenceDiagram
    participant B as Browser
    participant M as Session middleware
    participant DB as SQLite
    participant X as CurrentUser extractor
    participant H as Handler

    B->>M: request with session cookie
    M->>DB: look up session by token hash
    DB-->>M: session and user, or none
    M->>X: request with AuthHandle in extensions
    alt logged in
        X->>H: CurrentUser(user)
        H-->>B: page
    else not logged in, CurrentUser
        X-->>B: 401, "Log in to see this page"
    else not logged in, Option<CurrentUser>
        X->>H: None
        H-->>B: public page
    end
```

For convenience, `su_auth` has a `CurrentUser` extractor which pulls the data from `AuthHandle` that is being set by the `SessionManagerService` middleware which is executed in ever request. For pages that are both public and private (user auth required), the `Option<CurrentUser>` is used since the potential `CurrentUser` is needed to render the authenticated version of the navbar.
## Session refresh
Refreshes may be executed while the user is going around the website. But it doesn't refresh all the time. The session has to be at least a day old before it can attempt another refresh.

```mermaid
flowchart LR
    req["Request"] --> valid{"session valid?<br/>not expired,<br/>under 90 days old"}
    valid -- no --> anon["Logged out"]
    valid -- yes --> due{"refresh adds<br/>at least 1 day?"}
    due -- no --> handler["Handler runs"]
    due -- yes --> push["Extend to<br/>min(30 days, 90 days - age)<br/>and queue it"]
    push --> handler
    handler --> cookie["Set cookie<br/>with new expiry"]
```

To not hog write connections away from the rest of GNAWEX, refresh sessions are first batched so the middleware sends session data to a buffered channel (`mpsc`) which the worker picks up and batch refreshes all the sessions in one go.
## Refresh worker

```mermaid
flowchart LR
    buffer[("refresh buffer<br/>up to 256")] --> take["Take up to 64,<br/>dedupe by token hash"]
    take --> update["UPDATE sessions<br/>in one write"]
    update --> sleep["Sleep 500ms"]
    sleep --> take
```

This is just a simple `tokio` process. Tbh, the worst case scenario is the refresh attempts are forgotten if ever the server needs to restart. Which...I suppose is not the worst thing in the world.