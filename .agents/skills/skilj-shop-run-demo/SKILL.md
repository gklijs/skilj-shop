---
name: skilj-shop-run-demo
description: Launch the Skilj Shop demo, open the storefront, and walk through the seller and finance GraphQL reads and access boundaries. Also troubleshoot embedded PostgreSQL startup and switch to the Docker fallback.
---

# Run the demo

Work from the repository root. The expected results below come from the
[README walkthrough](../../../README.md#quickstart). If a result differs,
report the difference instead of changing code to make it match.

1. Check the prerequisites: `cargo --version` reports 1.95 or newer, and
   `curl` and `jq` are installed. If something is missing, show the user
   the install commands from
   [Launch the storefront](../../../README.md#launch-the-storefront).
   Do not run `sudo` yourself.
2. Start the server as a long-running background process that keeps
   running after your command returns. Send its output to a log file
   outside the repository, such as `${TMPDIR:-/tmp}/skilj-shop-demo.log`.

   ```sh
   unset DATABASE_URL
   cargo run --locked > "${TMPDIR:-/tmp}/skilj-shop-demo.log" 2>&1
   ```

   The first run compiles the crate and downloads PostgreSQL, which can
   take several minutes. Wait until the log contains `Storefront is ready`
   or `error:`. For a startup error, go to step 7.
3. The log holds five `export` lines with `GRAPHQL_URL` and the demo tokens.
   Shell state may not persist between your commands, so load them at the
   start of each command:

   ```sh
   eval "$(grep '^export ' "${TMPDIR:-/tmp}/skilj-shop-demo.log")"
   ```

   Keep the tokens out of tracked files and your replies. Point the user
   to the log if they want to paste the exports into their own terminal.
   The tokens change on every restart and expire after eight hours.
   On a fresh database, the log also prints a skilj superadmin bootstrap
   secret. The demo does not need it, so leave it unused and unrepeated.
4. Give the user the printed storefront URL, by default
   `http://127.0.0.1:8080/`. Then run the reads with
   [scripts/gql.sh](../../../scripts/gql.sh) and explain each result
   with the [access table](../../../README.md#how-access-is-enforced).

   | Command | Expected result |
   | --- | --- |
   | `scripts/gql.sh "$SELLER_TOKEN" queries/seller.graphql` | `order-1001`, `Mechanical keyboard, ISO layout`, quantity `1`, and a shipping address |
   | `scripts/gql.sh "$FINANCE_TOKEN" queries/finance.graphql` | `order-1001`, `alice@example.test`, `12995` cents, `EUR` |
   | `scripts/gql.sh "$SELLER_TOKEN" queries/finance.graphql` | `errors` with `Unknown type "shop_FinanceOrder"` |
   | `scripts/gql.sh "$FINANCE_TOKEN" queries/seller.graphql` | `errors` with `Unknown type "shop_FulfillmentOrder"` |
   | `scripts/gql.sh "$SELLER_TOKEN" queries/seller.graphql order-1002` | `errors`, because `order-1002` belongs to the other seller |
   | `scripts/gql.sh "$OTHER_SELLER_TOKEN" queries/seller.graphql order-1002` | The other seller's fulfillment view |
   | `scripts/gql.sh "$FINANCE_TOKEN" queries/finance.graphql order-1002` | Finance's view of the same order |

   For the schema check, filter `queries/introspection.graphql` as in
   [Inspect the schema for each role](../../../README.md#inspect-the-schema-for-each-role).
   The seller sees only `shop_FulfillmentOrder` and finance only
   `shop_FinanceOrder`.
5. To follow a browser order, ask the user to place one under
   **Place a demo order**. The log prints `Checkout placed order-…`.
   Read that ID as finance and as its seller: `SELLER_TOKEN` for the
   keyboard and desk mat, `OTHER_SELLER_TOKEN` for the dock. Finance
   sees the discounted price paid, not the list price.
6. For the terminal consoles, follow
   [Browse with the skilj consoles](../../../README.md#browse-with-the-skilj-consoles).
   Ask before running `cargo install`. `skilj-tui` is interactive, so give
   the user its command with `OPERATOR_TOKEN` rather than running it.
   `skilj-inspector` needs the demo started with `SKILJ_LOCAL_PORT=55433`.
   Keep the database URL and its password out of exports and tracked files.
7. Troubleshoot startup with the
   [database guide](../../../README.md#database-setup-and-troubleshooting).
   - `could not bind HTTP listener`: restart with another `PORT`, such as
     `PORT=8081`, and use the URLs the server prints.
   - `libxml2.so.2` or `initdb` cannot find `postgres`: run
     `ldd ~/.theseus/postgresql/18.6.0/bin/postgres` and report any
     `not found` libraries with the matching install command. If the host
     lacks a compatible library, offer the
     [Docker PostgreSQL fallback](../../../README.md#docker-postgresql-fallback).
     Ask before starting the container.
   - Ask before resetting either database. Removing `.demo/postgres` or
     the Docker container deletes the stored orders and grants.

Stop the demo by sending the server process SIGINT or SIGTERM so it shuts
down embedded PostgreSQL cleanly. Afterwards, `git status --short` should
show no generated demo files.
