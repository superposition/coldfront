# Cold Front commerce boundary

Cold Front is the host application for the commerce workflow. The shared
Topcoat Blocks registry supplies accessible, copy-to-own rendering source;
Cold Front owns the gritty visual language, catalog data, money math, network
policy, cart mutations, payment verification, and fulfillment decisions.

## Installed Topcoat blocks

The pinned registry commit is in `Cargo.toml`; the upstream hashes captured at
installation are recorded in `crates/coldfront-ui/components.toml`. The copied
source is then formatted and owned by this host.

- product card
- catalog filter bar
- cart line item
- order totals
- shipping address form
- payment route selector
- payment status
- order receipt

Do not move Cold Front copy, colors, provider names, database calls, or route
handlers into these block sources. Registry updates are reviewed first in the
standalone Topcoat Blocks Coatcheck workbench and then copied into this host.

## Staging workflow

1. A public visitor browses fictional field gear and receives an encrypted,
   opaque cart identifier.
2. Cart writes require a private-cookie CSRF token.
3. Checkout accepts and validates a US shipping address, then creates
   deterministic shipping and tax fixtures.
4. The visitor chooses a direct-USDC test route: Solana Devnet, Ethereum
   Sepolia, or Optimism Sepolia.
5. Reown AppKit may connect a testnet wallet when `REOWN_PROJECT_ID` exists.
   Wallet connection alone never changes payment or order state.
6. The staging simulator creates a unique `test_` transaction marker. The
   server rejects replay and commits the inventory reservation.
7. The non-production operator console requires a separate, explicit action
   before it creates a USPS test-environment label fixture.

Postgres stores products, inventory, carts, quotes, orders, reservations,
payment intents/events, fulfillments, and audit events. Local development may
use the in-memory fixture backend. Production fails closed without Postgres,
has no seeded products, rejects checkout, hides the simulator console, and
requires a persistent cookie key.

## Deliberate release gates

This repository does not yet send USDC, buy postage, calculate production tax,
or authorize operators server-side. Those are separate integrations with
their own credentials, webhooks, reconciliation, legal/risk review, and
browser acceptance evidence.

The public Clerk control remains optional. Do not treat its rendered user
button as server-side authorization for `/ops`; the operator simulator must
remain non-production until Clerk JWT verification and an operator role gate
are implemented.

## Railway staging

Create a Railway service from this repository and attach Postgres. Configure:

```text
APP_ENV=staging
DATABASE_URL=<Railway Postgres reference>
COOKIE_KEY=<persistent random secret, at least 32 characters>
CLERK_PUBLISHABLE_KEY=<optional browser key>
REOWN_PROJECT_ID=<optional testnet AppKit project>
```

The Docker image binds `0.0.0.0:$PORT`, runs embedded SQL migrations on boot,
and exposes `/health`. A deploy is acceptable only after the health endpoint
passes and the browser workflow reaches catalog, cart, checkout, payment
simulation, receipt, and label approval.
