---
name: skilj-shop-storefront
description: Add or edit Skilj Shop's public catalog products, including product cards, EUR list prices, bundled product images, and the demo checkout's products and customer profiles.
---

# Edit the storefront catalog

1. Edit the product cards in [storefront/index.html](../../../storefront/index.html).
   Follow the existing card structure with a name, short description, EUR
   list price with two decimal places, and an image with accurate alt text
   and intrinsic dimensions.
2. For a new image, add the WebP file under [storefront/](../../../storefront/)
   and serve it from an `/assets/` route in
   [src/storefront.rs](../../../src/storefront.rs). The router bundles assets
   at compile time, so rebuild or restart the demo after editing them.
3. Use fictional public catalog data. Keep order IDs, addresses, email,
   actual amounts paid, and demo tokens out of public HTML and assets.
   The one exception is the checkout receipt, which shows only the order
   ID of the order just placed.
   [Seeded purchases](../../../src/demo.rs) are independent fixtures.
4. Keep the checkout catalog in [src/checkout.rs](../../../src/checkout.rs)
   in step with the cards: each product's `key`, list price and seller,
   and a matching `<option>` in the checkout form. Customer profiles show
   only their name and discount in HTML; their email and address stay on
   the server.
5. Update catalog and asset assertions in
   [tests/access_control.rs](../../../tests/access_control.rs) for the
   changes. The helper `assert_storefront_serves_catalog_without_private_data`
   checks HTTP responses and guards against private data leaks. Run
   `cargo test --locked --test access_control` with the
   [embedded PostgreSQL prerequisites](../../../README.md#develop-and-verify).

Follow the [storefront quickstart](../../../README.md#launch-the-storefront)
and confirm the changed card, its image, and the displayed price at the
printed storefront URL.
