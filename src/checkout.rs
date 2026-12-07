//! The storefront's demo checkout: a fixed catalog and fictional customer
//! profiles. The browser only picks a product, a profile and a quantity;
//! the server fills in the price paid, the seller and the shipping details,
//! so a page can never forge them.
use crate::shop::OrderPayload;

pub struct Product {
    /// The form value `storefront/index.html` submits.
    pub key: &'static str,
    /// The name on the public product card.
    pub name: &'static str,
    /// The fulfillment description the seller reads.
    pub description: &'static str,
    /// The public list price per item, matching the product card.
    pub list_price_cents: i64,
    pub seller_id: &'static str,
}

pub const PRODUCTS: [Product; 3] = [
    Product {
        key: "keyboard",
        name: "Mechanical Keyboard",
        description: "Mechanical keyboard, ISO layout",
        list_price_cents: 13900,
        seller_id: "seller-a",
    },
    Product {
        key: "dock",
        name: "USB-C Dock",
        description: "USB-C docking station",
        list_price_cents: 8900,
        seller_id: "seller-b",
    },
    Product {
        key: "mat",
        name: "Felt Desk Mat",
        description: "Felt desk mat",
        list_price_cents: 3400,
        seller_id: "seller-a",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Discount {
    None,
    Percent(i64),
    VoucherCents(i64),
}

impl Discount {
    /// The amount paid for `total_cents` at list price, never below one cent.
    pub fn apply(self, total_cents: i64) -> i64 {
        let paid = match self {
            Discount::None => total_cents,
            Discount::Percent(percent) => total_cents * (100 - percent) / 100,
            Discount::VoucherCents(voucher) => total_cents - voucher,
        };
        paid.max(1)
    }
}

/// A fictional customer. Only `key`, `name` and the discount label appear
/// in public HTML; the email and address go into the order's private fields.
pub struct Profile {
    pub key: &'static str,
    pub name: &'static str,
    pub email: &'static str,
    pub address: &'static str,
    pub discount: Discount,
}

pub const PROFILES: [Profile; 3] = [
    Profile {
        key: "carol",
        name: "Carol",
        email: "carol@example.test",
        address: "Sample Road 3, 2511 AA The Hague",
        discount: Discount::None,
    },
    Profile {
        key: "dave",
        name: "Dave",
        email: "dave@example.test",
        address: "Fixture Lane 21, 3511 BC Utrecht",
        discount: Discount::Percent(10),
    },
    Profile {
        key: "erin",
        name: "Erin",
        email: "erin@example.test",
        address: "Mock Avenue 40, 9711 DE Groningen",
        discount: Discount::VoucherCents(500),
    },
];

pub const MAX_QUANTITY: i32 = 5;

pub fn product(key: &str) -> Option<&'static Product> {
    PRODUCTS.iter().find(|product| product.key == key)
}

pub fn profile(key: &str) -> Option<&'static Profile> {
    PROFILES.iter().find(|profile| profile.key == key)
}

/// The `PlaceOrder` payload for one checkout.
pub fn order(
    order_id: String,
    product: &Product,
    profile: &Profile,
    quantity: i32,
) -> OrderPayload {
    OrderPayload {
        order_id,
        seller_id: product.seller_id.into(),
        email: profile.email.into(),
        price_paid_cents: profile
            .discount
            .apply(product.list_price_cents * i64::from(quantity)),
        currency: "EUR".into(),
        address: profile.address.into(),
        description: product.description.into(),
        quantity,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discounts_lower_the_list_price_total() {
        assert_eq!(Discount::None.apply(13900), 13900);
        assert_eq!(Discount::Percent(10).apply(17800), 16020);
        assert_eq!(Discount::VoucherCents(500).apply(3400), 2900);
        assert_eq!(Discount::VoucherCents(500).apply(300), 1);
    }

    #[test]
    fn checkout_order_takes_seller_and_price_from_the_catalog() {
        let order = order(
            "order-test".into(),
            product("dock").unwrap(),
            profile("dave").unwrap(),
            2,
        );
        assert_eq!(order.seller_id, "seller-b");
        assert_eq!(order.price_paid_cents, 16020);
        assert_eq!(order.email, "dave@example.test");
        assert_eq!(order.quantity, 2);
    }
}
