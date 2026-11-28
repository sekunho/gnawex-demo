# GNAWEX

A take home project assignment using a toy project idea I had some time ago.

## Documentation

- Local setup and development: [docs/LOCAL_SETUP.md](./docs/LOCAL_SETUP.md)
- Environment variables: [docs/ENVIRONMENT.md](./docs/ENVIRONMENT.md)
- Deployment: [docs/DEPLOYMENT.md](./docs/DEPLOYMENT.md)
- Architecture: [docs/ARCHITECTURE.md](./docs/ARCHITECTURE.md)
- Project structure: [docs/PROJECT_STRUCTURE.md](./docs/PROJECT_STRUCTURE.md)
- Authentication: [docs/AUTHENTICATION.md](./docs/AUTHENTICATION.md)
- Orders: [docs/ORDERS.md](./docs/ORDERS.md)

## Features

- [x] Sign up, log in, log out
  - [x] Sessions with batched refresh
  - [x] Rate limits per IP and per username
- [x] Catalog of MouseHunt givable items
- [x] Item page
- [x] Place a buy or sell order
  - [x] Batch price and size
  - [x] Auto-match orders
  - [x] Trades are created in the same transaction
  - [x] Errors show in the form
- [x] Order page
- [x] My orders
- [x] My trades
  - [x] Confirm that you received it, from either side
  - [x] Report a problem
  - [x] Link to the other user's MouseHunt profile
- [x] Deployed on Fly
- [ ] Account verification with the MouseHunt profile (optional for 2h scope)
- [ ] Worker to delete expired sessions (optional for 2h scope)

### Out of scope (for now)

- Escrow account
- Profile reputation
- Price history and charts
- Trade cancellation
- Dispute resolution
- Other order matching methods
- Polished UI

> [!IMPORTANT]
> AI was used in development for this take home project as it is one of the
requirements. The spec was created and planned first thoroughly before the actual
implementation which is what it used as basis.
