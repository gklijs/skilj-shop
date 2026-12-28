# Skilj Shop

Skilj Shop is a small GraphQL demo built on **skilj 0.4.0**. It shows how
a seller can fulfill a purchase using its shipping details while finance
reconciles the same purchase using its payment details. The server
enforces what each role can see.

![Skilj Shop storefront showing the mechanical keyboard, USB-C dock, and felt desk mat](docs/storefront.png)

## Quickstart

With Codex or Claude Code, start the agent at the repository root and
ask it to run the demo. The
[skilj-shop-run-demo](.agents/skills/skilj-shop-run-demo/SKILL.md) skill
launches the server and runs the walkthrough below. See
[Review the project skills](#review-the-project-skills).

### Launch the storefront

Install Rust and Cargo 1.95 or newer and a browser. On Debian 12 or
Ubuntu 26.04, install the build tools and the `curl` and `jq` tools used
in the walkthrough. [Install Rust and Cargo with rustup](https://rustup.rs/).

```sh
sudo apt-get update
sudo apt-get install -y build-essential cmake pkg-config libssl-dev ca-certificates git curl jq
```

On Debian 12 (bookworm) x86-64, install the runtime libraries and UTC
time zone data for embedded PostgreSQL.

```sh
sudo apt-get install -y libssl3 libxml2 liblz4-1 libzstd1 libgssapi-krb5-2 zlib1g tzdata
```

Clone the repo and start the demo as a regular user. The first launch
needs outbound HTTPS for the Rust dependencies and embedded PostgreSQL
download. On Ubuntu 26.04 or another host missing the embedded
binary's libraries, clone the repo and use the
[Docker PostgreSQL fallback](#docker-postgresql-fallback) to launch it.

```sh
git clone https://github.com/gklijs/skilj-shop.git
cd skilj-shop
unset DATABASE_URL
cargo run --locked
```

When the server prints `Storefront is ready`, open
[http://127.0.0.1:8080/](http://127.0.0.1:8080/) in your browser. The
storefront shows the fictional catalog and links to the seller and
finance walkthrough and to an event storming board at `/event-storming`.
The board follows an order from checkout to the seller and finance read
models, and previews a possible inventory context that is not built.
The same server hosts GraphQL at
`http://127.0.0.1:8080/graphql`. Set `PORT` before startup to use another
port and open the storefront URL printed by the server.

### Set the demo tokens

Keep the server running. In a second terminal at the repository root,
paste the five complete `export` lines from startup. They set
`GRAPHQL_URL`, `SELLER_TOKEN`, `OTHER_SELLER_TOKEN`, `FINANCE_TOKEN`, and
`OPERATOR_TOKEN`. The walkthrough uses the seller and finance tokens;
`OPERATOR_TOKEN` is the demo operator's admin token for
[skilj-tui](#operate-the-shop-with-skilj-tui).
The tokens expire after eight hours. Paste fresh exports after each restart.

Run the walkthrough's commands in that terminal. They use
[scripts/gql.sh](scripts/gql.sh) to send a checked-in query to the endpoint
with the selected bearer token. It takes the token, the query file, and
an optional order ID, which defaults to `order-1001`.

### Fulfill order-1001 as the seller

Run the seller query. Its `data.projection` contains the order ID,
product description, quantity, and shipping address. [Seller query](queries/seller.graphql)

```sh
scripts/gql.sh "$SELLER_TOKEN" queries/seller.graphql
```

```json
{
  "data": {
    "projection": {
      "orderId": "order-1001",
      "description": "Mechanical keyboard, ISO layout",
      "quantity": 1,
      "address": "Demo Street 12, 1234 AB Amsterdam"
    }
  }
}
```

### Reconcile order-1001 as finance

Run the finance query. The same `orderId` identifies the purchase.
The projection gives finance the customer email and the amount
paid, `12995` cents (€129.95). [Finance query](queries/finance.graphql)

```sh
scripts/gql.sh "$FINANCE_TOKEN" queries/finance.graphql
```

```json
{
  "data": {
    "projection": {
      "orderId": "order-1001",
      "email": "alice@example.test",
      "pricePaidCents": 12995,
      "currency": "EUR"
    }
  }
}
```

### Place your own order in the browser

Under the catalog, **Place a demo order** buys a product as one of three
fictional customers: Carol pays the list price, Dave gets 10% off, and
Erin has a €5 voucher. The server fills in the customer's email and
address, the product's seller, and the price paid after the discount. It
submits `PlaceOrder` as the demo operator, so the browser never holds a
token. The keyboard and the desk mat are sold by `seller-a`, the dock by
`seller-b`.

The receipt shows only the new order ID, such as `order-3f9a1c2e`, with
the commands that read it back. The demo also prints the ID. Pass it to
`scripts/gql.sh` as the order to read. Use `OTHER_SELLER_TOKEN` for a dock:

```sh
scripts/gql.sh "$SELLER_TOKEN" queries/seller.graphql order-3f9a1c2e
scripts/gql.sh "$FINANCE_TOKEN" queries/finance.graphql order-3f9a1c2e
```

Finance sees the discounted `pricePaidCents`, not the list price. The
other seller is denied, as for the seeded orders. Browser orders are
stored in the demo database with the seeded ones and survive restarts.

## Try the access boundaries

### Swap roles or ask for a private field

Run each query with the other role's token. Look for
`Unknown type "shop_FinanceOrder"` in the first response's `errors` array
and `Unknown type "shop_FulfillmentOrder"` in the second.

```sh
scripts/gql.sh "$SELLER_TOKEN" queries/finance.graphql
scripts/gql.sh "$FINANCE_TOKEN" queries/seller.graphql
```

Adding `email` or `pricePaidCents` to the seller query's
`shop_FulfillmentOrder` fragment also fails GraphQL validation.

### Try the other seller's order

The first request returns GraphQL errors because `order-1002` belongs to
the other seller. The second returns that seller's fulfillment view,
and the third returns finance's view of the same order.

```sh
scripts/gql.sh "$SELLER_TOKEN" queries/seller.graphql order-1002
scripts/gql.sh "$OTHER_SELLER_TOKEN" queries/seller.graphql order-1002
scripts/gql.sh "$FINANCE_TOKEN" queries/finance.graphql order-1002
```

### Inspect the schema for each role

Filter the introspection response to the shop's order projection types.
The seller command prints `shop_FulfillmentOrder` and the finance command
prints `shop_FinanceOrder`. Refresh your GraphQL client's schema when
switching tokens. [Introspection query](queries/introspection.graphql)

```sh
scripts/gql.sh "$SELLER_TOKEN" queries/introspection.graphql |
  jq -r '.data.__schema.types[].name | select(. == "shop_FulfillmentOrder" or . == "shop_FinanceOrder")'
scripts/gql.sh "$FINANCE_TOKEN" queries/introspection.graphql |
  jq -r '.data.__schema.types[].name | select(. == "shop_FulfillmentOrder" or . == "shop_FinanceOrder")'
```

## How access is enforced

| Data | Seller | Finance |
| --- | --- | --- |
| Order reference | Own orders | All orders |
| Product description and quantity | Yes | No |
| Shipping address | Yes | No |
| Customer email | No | Yes |
| Actual price paid and currency | No | Yes |

PostgreSQL stores the role grants. Sellers have the `fulfillment`
capability and a seller scope, and finance has the `finance` capability.
Both grants are read-only. The trusted demo operator places the seeded
orders on startup.

`PlaceOrder` emits `OrderPlaced`. Two synchronous, keyed projections,
`FulfillmentOrder` and `FinanceOrder`, copy the fields needed by their
audiences and require the corresponding capability. Owner tags restrict
seller reads to `seller-a` or `seller-b`. The command's consistency query
prevents duplicate purchases for a globally unique order ID.

The source command and event also declare matching capability-based
private fields. Generic command and event reads require admin access.
Even an admin without a field's capability receives `null` for it. This
is read-time redaction. GraphQL projection fields use camelCase
(`orderId`, `pricePaidCents`), while command payload JSON uses the Rust
field names (`order_id`, `price_paid_cents`).

Authentication validates RS256 JWTs against a loopback JWKS server. The
demo seeds roles and prints tokens for local use. The seeded description
and shipping address keep the customer's email and payment details out
of the fulfillment view.

## Browse with the skilj consoles

skilj ships two terminal consoles. `skilj-tui` works through GraphQL as
the demo operator. `skilj-inspector` reads PostgreSQL directly, without
GraphQL, so it needs no token. Embedded PostgreSQL stops with the demo,
so keep the demo running; a Docker database stays readable after the
demo stops. Install the versions that match the
demo's skilj pin:

```sh
cargo install --locked skilj-tui --version 0.4.0
cargo install --locked skilj-inspector --version 0.4.0
```

### Operate the shop with skilj-tui

Keep the server running. In the terminal with the demo exports, start
the console as the demo operator:

```sh
skilj-tui --endpoint "$GRAPHQL_URL" --bounded-context shop --token "$OPERATOR_TOKEN"
```

The console has tabs for event types, command types, projections, and
parked deliveries. Each panel title lists its keys, and Esc or Ctrl+C
quits. Browse the `PlaceOrder` commands and the `OrderPlaced` events
they emit. The operator is an admin without the `fulfillment` or
`finance` capability, so the private fields on commands and events read
as `null`, and the `FulfillmentOrder` and `FinanceOrder` projections are
closed to it, as described in
[How access is enforced](#how-access-is-enforced). Use the seller and
finance tokens to read the projections.

The command types tab can submit `PlaceOrder`, which writes a real order
to the demo database. Use a new order ID; the consistency query rejects
duplicates. Seller and finance tokens are read-only roles and cannot use
the console's admin reads. The operator token expires with the others
after eight hours.

### Read the database with skilj-inspector

The inspector needs the database URL instead of a token. The embedded
PostgreSQL picks a free port on each start, so start the demo on a fixed
port when you plan to use the inspector:

```sh
unset DATABASE_URL
SKILJ_LOCAL_PORT=55433 cargo run --locked
```

From the repository root, pass the URL for that run only:

```sh
DATABASE_URL="postgres://postgres:$(cat .demo/postgres.pgpass)@127.0.0.1:55433/skilj" skilj-inspector
```

Pick the `shop` bounded context and press Enter to browse its types,
events, and projection state. Press q or Esc to quit. With the
[Docker PostgreSQL fallback](#docker-postgresql-fallback), use the same
`DATABASE_URL` that started the demo. `skilj-inspector mcp` serves the
same reads to an agent over MCP.

The inspector bypasses the GraphQL roles and grants, and the URL holds
the embedded cluster's superuser password. Keep it out of exports and
tracked files. An exported `DATABASE_URL` also makes the next
`cargo run` skip embedded PostgreSQL. Use the inspector only against
local demo data.

## Database setup and troubleshooting

### Embedded PostgreSQL

On first launch, skilj downloads PostgreSQL **18.6.0** from the Theseus
GitHub releases into `~/.theseus/postgresql`. Allow outbound HTTPS to
GitHub and its release downloads. Cargo downloads the locked Rust
dependencies separately during the build.

If startup reports `libxml2.so.2: cannot open shared object file` or
`initdb` says it cannot find the `postgres` program, check the downloaded
binary's dependencies.

```sh
ldd ~/.theseus/postgresql/18.6.0/bin/postgres
```

A `not found` entry identifies a missing runtime library. On Debian 12,
`libxml2` supplies `libxml2.so.2`. Install the runtime packages from the
[quickstart](#launch-the-storefront) and retry. If the host supplies only a
newer ABI, use the [Docker PostgreSQL fallback](#docker-postgresql-fallback).

Stop the app with Ctrl-C. Relaunch with `cargo run --locked` to reuse the
default embedded database. To reset it, stop the app and run this command
from the repository root.

```sh
rm -rf -- .demo/postgres .demo/postgres.pgpass
```

This deletes the default local PostgreSQL cluster, including its orders
and grants, and its generated password file. The next embedded launch
recreates them. Keep `.demo/keys.json` with any demo database you still
use. It holds the demo encryption key shared by both launch modes in the
checkout.

### Docker PostgreSQL fallback

With Docker running and `openssl` installed, start a PostgreSQL 18.6
container with a dedicated `shop_demo` database and a loopback-only port.
Run these commands in the terminal where you will start the Rust app.

```sh
SKILJ_SHOP_DB_PASSWORD=$(openssl rand -hex 16)
docker run -d --name skilj-shop-postgres \
  -p 127.0.0.1:55432:5432 \
  -e POSTGRES_DB=shop_demo -e POSTGRES_USER=shop_demo \
  -e POSTGRES_PASSWORD="$SKILJ_SHOP_DB_PASSWORD" postgres:18.6-alpine
docker exec skilj-shop-postgres pg_isready -h 127.0.0.1 -U shop_demo -d shop_demo
```

Repeat the `pg_isready` command until it reports `accepting connections`,
then launch from the repository root. The `DATABASE_URL` setting bypasses
the embedded PostgreSQL startup and download.

```sh
DATABASE_URL="postgres://shop_demo:$SKILJ_SHOP_DB_PASSWORD@127.0.0.1:55432/shop_demo" cargo run --locked
```

Stop the app with Ctrl-C and repeat the launch command in the same
terminal to reuse the running container. Use
`docker stop skilj-shop-postgres` to stop PostgreSQL and keep its data.
Use `docker start skilj-shop-postgres` and repeat the readiness check to
resume it. To reset this database, stop the app and run the following
commands.

```sh
docker stop skilj-shop-postgres
docker rm -v skilj-shop-postgres
unset SKILJ_SHOP_DB_PASSWORD
```

`docker rm -v` deletes the dedicated container and its anonymous database
volume, including both purchases and the demo grants.

### Check a restart

After restarting in either mode, paste the new exports and run all four
reads. Each response should return the requested `data.projection.orderId`
and the fields for that role.

```sh
scripts/gql.sh "$SELLER_TOKEN" queries/seller.graphql order-1001
scripts/gql.sh "$FINANCE_TOKEN" queries/finance.graphql order-1001
scripts/gql.sh "$OTHER_SELLER_TOKEN" queries/seller.graphql order-1002
scripts/gql.sh "$FINANCE_TOKEN" queries/finance.graphql order-1002
```

After shutdown, `git status --short` should show no generated demo files.
Git ignores `target/`, `.demo/`, and local environment files such as `.env`.

### Setup verification

The embedded setup, first download, and test suite were exercised on
Debian 12.15 x86-64 using `rust:1-bookworm` with Rust 1.99.1. The
`libxml2.so.2` startup error and the Docker fallback were exercised on
Ubuntu 26.04.1 LTS x86-64 on WSL2 with Rust 1.100.0. Both setups served the
seeded purchases under their authorized roles after an app restart.
[First-run verification in issue #1](https://github.com/gklijs/skilj-shop/issues/1)

## Develop and verify

| Path | Contents |
| --- | --- |
| [src/main.rs](src/main.rs) and [src/lib.rs](src/lib.rs) | Server entry point and shop registration |
| [src/demo.rs](src/demo.rs) | Demo identities, JWTs, and seeded purchases |
| [src/shop.rs](src/shop.rs) | Order domain, projections, and access policies |
| [src/storefront.rs](src/storefront.rs) and [storefront/](storefront/) | Public routes, checkout receipt, event storming board, HTML, CSS, and product images |
| [src/checkout.rs](src/checkout.rs) | Checkout catalog, fictional customer profiles, and discounts |
| [queries/](queries/) | Seller, finance, and schema introspection operations |
| [scripts/gql.sh](scripts/gql.sh) | Sends a checked-in query with a demo token |
| [tests/orders.rs](tests/orders.rs) | Order validation tests |
| [tests/access_control.rs](tests/access_control.rs) | PostgreSQL-backed access-control and storefront checks |
| [AGENTS.md](AGENTS.md) | Contributor guidance |
| [.agents/skills/](.agents/skills/) | Project skills for coding agents |

Install `rustfmt` and `clippy` with `rustup component add rustfmt clippy`
if needed. Run these commands from the repository root.

```sh
cargo build --locked
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

The access-control test starts its own isolated embedded PostgreSQL
database in the system temporary directory, even when `DATABASE_URL` is
set. It needs a regular user, the
[embedded runtime libraries](#launch-the-storefront), and download access
on first run. To run it by itself, use:

```sh
cargo test --locked --test access_control
```

### Review the project skills

Start Codex or Claude Code at the repository root to discover the skills
under `.agents/skills`. Claude Code finds them through the `.claude/skills`
symlink. They are included in the checkout and need no personal skill
installation. On Windows, enable Git symlinks before cloning for
Claude Code to find them.

| Task | Skill |
| --- | --- |
| Launch the demo and walk through the role checks | [skilj-shop-run-demo](.agents/skills/skilj-shop-run-demo/SKILL.md) |
| Edit the public catalog or add a product image | [skilj-shop-storefront](.agents/skills/skilj-shop-storefront/SKILL.md) |
| Change what a seller or finance can read | [skilj-shop-projections](.agents/skills/skilj-shop-projections/SKILL.md) |

Skilj 0.4.0 ships six maintained guides inside the published `skilj` crate.
The run-demo and storefront skills are original to this demo. The projection skill adapts
the upstream guide's projection mechanics to the shop's manual registration,
role grants, and regression tests. The upstream crate is dual-licensed under
MIT or Apache-2.0. The adapted material is redistributed under MIT with its
original copyright and permission notice. [Skilj 0.4.0 guide index](https://github.com/gklijs/SkilJ/blob/v0.4.0/skilj/agent-guides/README.md) · [Projection reference](https://github.com/gklijs/SkilJ/blob/v0.4.0/skilj/agent-guides/skilj/references/projection.md) · [Bundled MIT notice](.agents/skills/skilj-shop-projections/LICENSE-MIT)

When upgrading skilj, review `agent-guides/` in the newly locked `skilj`
crate. `cargo metadata --locked --format-version 1` reports that package's
`manifest_path`. Compare its projection guide with the pinned source above,
then check the local instructions against the new projection API,
registration behavior, and access-control contracts. Update the provenance
and license notice if the bundled source changes. Check skill discovery in
fresh Codex and Claude Code sessions and rerun the catalog and role checks
described in the skills.

## License

MIT, see [LICENSE](LICENSE). The bundled projections skill keeps its own
MIT notice in [`.agents/skills/skilj-shop-projections/LICENSE-MIT`](.agents/skills/skilj-shop-projections/LICENSE-MIT).
