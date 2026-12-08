use axum::{
    extract::State,
    http::{header::CONTENT_TYPE, StatusCode},
    response::Html,
    routing::{get, post},
    Form, Router,
};
use rsa::rand_core::{OsRng, RngCore};
use serde::Deserialize;

use crate::{
    checkout::{self, Product, Profile, MAX_QUANTITY},
    demo::{Checkout, Placement},
};

pub(crate) fn router(checkout: Checkout) -> Router {
    Router::new()
        .route("/checkout", post(place_order))
        .route(
            "/",
            get(|| async { Html(include_str!("../storefront/index.html")) }),
        )
        .route(
            "/walkthrough",
            get(|| async { Html(include_str!("../storefront/walkthrough.html")) }),
        )
        .route(
            "/event-storming",
            get(|| async { Html(include_str!("../storefront/event-storming.html")) }),
        )
        .route(
            "/assets/storefront.css",
            get(|| async {
                (
                    [(CONTENT_TYPE, "text/css; charset=utf-8")],
                    include_str!("../storefront/storefront.css"),
                )
            }),
        )
        .route(
            "/assets/keyboard.webp",
            get(|| async {
                (
                    [(CONTENT_TYPE, "image/webp")],
                    include_bytes!("../storefront/keyboard.webp").as_slice(),
                )
            }),
        )
        .route(
            "/assets/dock.webp",
            get(|| async {
                (
                    [(CONTENT_TYPE, "image/webp")],
                    include_bytes!("../storefront/dock.webp").as_slice(),
                )
            }),
        )
        .route(
            "/assets/mat.webp",
            get(|| async {
                (
                    [(CONTENT_TYPE, "image/webp")],
                    include_bytes!("../storefront/mat.webp").as_slice(),
                )
            }),
        )
        .with_state(checkout)
}

#[derive(Deserialize)]
struct CheckoutForm {
    product: String,
    profile: String,
    quantity: i32,
}

async fn place_order(
    State(checkout): State<Checkout>,
    Form(form): Form<CheckoutForm>,
) -> (StatusCode, Html<String>) {
    let (Some(product), Some(profile)) = (
        checkout::product(&form.product),
        checkout::profile(&form.profile),
    ) else {
        return failure(
            StatusCode::BAD_REQUEST,
            "Pick a product and a customer from the catalog.",
        );
    };
    if !(1..=MAX_QUANTITY).contains(&form.quantity) {
        return failure(
            StatusCode::BAD_REQUEST,
            &format!("Pick a quantity from 1 to {MAX_QUANTITY}."),
        );
    }
    let order_id = format!("order-{:08x}", OsRng.next_u32());
    let order = checkout::order(order_id.clone(), product, profile, form.quantity);
    match checkout.place(&order).await {
        Ok(Placement::Accepted) => {
            println!(
                "Checkout placed {order_id}: {} x {} for {}",
                form.quantity, product.name, profile.name
            );
            (
                StatusCode::OK,
                Html(receipt(&order_id, product, profile, form.quantity)),
            )
        }
        Ok(Placement::Rejected(reason)) => failure(
            StatusCode::CONFLICT,
            &format!("The order was rejected: {reason}."),
        ),
        Err(error) => {
            eprintln!("checkout failed: {error}");
            failure(
                StatusCode::INTERNAL_SERVER_ERROR,
                "The order could not be placed. See the server output for details.",
            )
        }
    }
}

/// Shows the order ID so it can be read back with `scripts/gql.sh`.
/// The price paid, email and address stay out of the page.
fn receipt(order_id: &str, product: &Product, profile: &Profile, quantity: i32) -> String {
    let seller_token = if product.seller_id == "seller-a" {
        "SELLER_TOKEN"
    } else {
        "OTHER_SELLER_TOKEN"
    };
    page(
        "Order placed",
        &format!(
            r#"<p>{quantity} &times; {product} for {customer}, sold by {seller}.</p>
        <p class="order-id">Order ID <code>{order_id}</code></p>
        <section>
            <h2>Read it back</h2>
            <p>In a terminal with the demo exports, run these from the repository root to read the order as its seller and as finance:</p>
            <pre><code>scripts/gql.sh "${seller_token}" queries/seller.graphql {order_id}
scripts/gql.sh "$FINANCE_TOKEN" queries/finance.graphql {order_id}</code></pre>
        </section>"#,
            product = escape(product.name),
            customer = escape(profile.name),
            seller = escape(product.seller_id),
        ),
    )
}

fn failure(status: StatusCode, message: &str) -> (StatusCode, Html<String>) {
    (
        status,
        Html(page(
            "Order not placed",
            &format!("<p>{}</p>", escape(message)),
        )),
    )
}

fn page(title: &str, content: &str) -> String {
    format!(
        r#"<!doctype html>
<html lang="en">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>Skilj Shop — {title}</title>
    <link rel="icon" href="data:,">
    <link rel="stylesheet" href="/assets/storefront.css">
</head>
<body>
    <header class="site-header">
        <div class="wrap header-inner">
            <div class="wordmark"><span class="brand-mark" aria-hidden="true"></span>Skilj Shop</div>
            <nav aria-label="Demo">
                <a class="nav-link" href="/"><span aria-hidden="true">←</span> Back to catalog</a>
            </nav>
        </div>
    </header>

    <main class="wrap guide">
        <h1>{title}</h1>
        {content}
    </main>
</body>
</html>
"#
    )
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
