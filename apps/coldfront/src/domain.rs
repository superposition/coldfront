use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Product {
    pub id: Uuid,
    pub slug: String,
    pub sku: String,
    pub category: String,
    pub name: String,
    pub codename: String,
    pub summary: String,
    pub description: String,
    pub image_url: Option<String>,
    pub price_cents: i64,
    pub inventory: i32,
    pub weight_grams: i32,
    pub length_mm: i32,
    pub width_mm: i32,
    pub height_mm: i32,
    pub active: bool,
}

impl Product {
    #[must_use]
    pub fn staging_fixtures() -> Vec<Self> {
        vec![
            Self {
                id: Uuid::from_u128(0xcf00_0000_0000_0000_0000_0000_0000_0001),
                slug: "cipher-field-jacket".to_owned(),
                sku: "CF-JKT-01".to_owned(),
                category: "Apparel".to_owned(),
                name: "Cipher Field Jacket".to_owned(),
                codename: "BLACK ICE / 01".to_owned(),
                summary: "Low-profile shell for wet streets, cold platforms, and fast exits."
                    .to_owned(),
                description: "A fictional staging product: weather shell, concealed document pocket, and a cut that stays quiet under movement. No real inventory is offered from this environment.".to_owned(),
                image_url: None,
                price_cents: 18_400,
                inventory: 7,
                weight_grams: 980,
                length_mm: 420,
                width_mm: 310,
                height_mm: 90,
                active: true,
            },
            Self {
                id: Uuid::from_u128(0xcf00_0000_0000_0000_0000_0000_0000_0002),
                slug: "dead-drop-sling".to_owned(),
                sku: "CF-BAG-04".to_owned(),
                category: "Carry".to_owned(),
                name: "Dead Drop Sling".to_owned(),
                codename: "COURIER / 04".to_owned(),
                summary: "Compact cross-body carry for documents, radio, and one clean passport."
                    .to_owned(),
                description: "A fictional staging product with an ambidextrous strap, internal dividers, and a deliberately anonymous profile.".to_owned(),
                image_url: None,
                price_cents: 12_800,
                inventory: 3,
                weight_grams: 620,
                length_mm: 330,
                width_mm: 220,
                height_mm: 120,
                active: true,
            },
            Self {
                id: Uuid::from_u128(0xcf00_0000_0000_0000_0000_0000_0000_0003),
                slug: "one-time-pad-notebook".to_owned(),
                sku: "CF-NBK-07".to_owned(),
                category: "Desk".to_owned(),
                name: "One-Time Pad Notebook".to_owned(),
                codename: "BURN NOTE / 07".to_owned(),
                summary: "Numbered field pages, hard cover, and no cloud account."
                    .to_owned(),
                description: "A fictional staging notebook for briefing fragments, route codes, and anything that should never become a notification.".to_owned(),
                image_url: None,
                price_cents: 2_400,
                inventory: 18,
                weight_grams: 280,
                length_mm: 220,
                width_mm: 150,
                height_mm: 24,
                active: true,
            },
            Self {
                id: Uuid::from_u128(0xcf00_0000_0000_0000_0000_0000_0000_0004),
                slug: "signal-watch-cap".to_owned(),
                sku: "CF-CAP-09".to_owned(),
                category: "Apparel".to_owned(),
                name: "Signal Watch Cap".to_owned(),
                codename: "NIGHT SHIFT / 09".to_owned(),
                summary: "Dense merino watch cap for long surveillance and bad coffee."
                    .to_owned(),
                description: "A fictional staging product with a close fit and no visible branding."
                    .to_owned(),
                image_url: None,
                price_cents: 4_800,
                inventory: 0,
                weight_grams: 140,
                length_mm: 240,
                width_mm: 190,
                height_mm: 40,
                active: true,
            },
        ]
    }

    #[must_use]
    pub fn price(&self) -> String {
        format_usd(self.price_cents)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CartLine {
    pub product: Product,
    pub quantity: u32,
}

impl CartLine {
    #[must_use]
    pub fn line_total_cents(&self) -> i64 {
        self.product.price_cents * i64::from(self.quantity)
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Cart {
    pub id: Uuid,
    pub lines: Vec<CartLine>,
}

impl Cart {
    #[must_use]
    pub fn subtotal_cents(&self) -> i64 {
        self.lines.iter().map(CartLine::line_total_cents).sum()
    }

    #[must_use]
    pub fn item_count(&self) -> u32 {
        self.lines.iter().map(|line| line.quantity).sum()
    }

    #[must_use]
    pub fn total_weight_grams(&self) -> i64 {
        self.lines
            .iter()
            .map(|line| i64::from(line.product.weight_grams) * i64::from(line.quantity))
            .sum()
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShippingAddress {
    pub name: String,
    pub email: String,
    pub phone: String,
    pub line1: String,
    pub line2: String,
    pub city: String,
    pub region: String,
    pub postal_code: String,
    pub country: String,
}

impl ShippingAddress {
    #[must_use]
    pub fn validate_us(&self) -> Vec<(String, String)> {
        let mut errors = Vec::new();
        for (field, value, message) in [
            ("name", self.name.trim(), "Enter the recipient name."),
            ("email", self.email.trim(), "Enter an email address."),
            ("phone", self.phone.trim(), "Enter a phone number."),
            ("line1", self.line1.trim(), "Enter a street address."),
            ("city", self.city.trim(), "Enter a city."),
            ("region", self.region.trim(), "Enter a state."),
            (
                "postal_code",
                self.postal_code.trim(),
                "Enter a US postal code.",
            ),
        ] {
            if value.is_empty() {
                errors.push((field.to_owned(), message.to_owned()));
            }
        }
        if self.country != "US" {
            errors.push((
                "country".to_owned(),
                "Cold Front staging ships to US addresses only.".to_owned(),
            ));
        }
        let postal_digits = self
            .postal_code
            .chars()
            .filter(char::is_ascii_digit)
            .count();
        if !self.postal_code.is_empty() && !matches!(postal_digits, 5 | 9) {
            errors.push((
                "postal_code".to_owned(),
                "Enter a five- or nine-digit US postal code.".to_owned(),
            ));
        }
        errors
    }

    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        let mut lines = vec![self.name.clone(), self.line1.clone()];
        if !self.line2.trim().is_empty() {
            lines.push(self.line2.clone());
        }
        lines.push(format!(
            "{}, {} {}",
            self.city, self.region, self.postal_code
        ));
        lines.push("United States".to_owned());
        lines
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShippingQuote {
    pub carrier: String,
    pub service: String,
    pub amount_cents: i64,
    pub estimated_days: String,
    pub fixture: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TaxQuote {
    pub amount_cents: i64,
    pub source: String,
    pub fixture: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CheckoutQuote {
    pub subtotal_cents: i64,
    pub shipping: ShippingQuote,
    pub tax: TaxQuote,
    pub total_cents: i64,
}

impl CheckoutQuote {
    #[must_use]
    pub fn total_usdc_micros(&self) -> i64 {
        self.total_cents * 10_000
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PaymentRoute {
    pub id: String,
    pub network: String,
    pub asset: String,
    pub environment: String,
    pub available: bool,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PaymentState {
    AwaitingWallet,
    AwaitingTransfer,
    Confirming,
    Paid,
    Expired,
    Canceled,
    ManualReview,
}

impl PaymentState {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AwaitingWallet => "awaiting_wallet",
            Self::AwaitingTransfer => "awaiting_transfer",
            Self::Confirming => "confirming",
            Self::Paid => "paid",
            Self::Expired => "expired",
            Self::Canceled => "canceled",
            Self::ManualReview => "manual_review",
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OrderState {
    AwaitingPayment,
    Paid,
    FulfillmentReview,
    LabelPurchased,
    Shipped,
    Canceled,
    ManualReview,
}

impl OrderState {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AwaitingPayment => "awaiting_payment",
            Self::Paid => "paid",
            Self::FulfillmentReview => "fulfillment_review",
            Self::LabelPurchased => "label_purchased",
            Self::Shipped => "shipped",
            Self::Canceled => "canceled",
            Self::ManualReview => "manual_review",
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::AwaitingPayment => "Awaiting payment",
            Self::Paid => "Paid",
            Self::FulfillmentReview => "Fulfillment review",
            Self::LabelPurchased => "Label purchased",
            Self::Shipped => "Shipped",
            Self::Canceled => "Canceled",
            Self::ManualReview => "Manual review",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PaymentIntent {
    pub public_id: String,
    pub route: PaymentRoute,
    pub amount_usdc_micros: i64,
    pub recipient: String,
    pub state: PaymentState,
    pub transaction_hash: Option<String>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Order {
    pub public_id: String,
    pub cart: Cart,
    pub address: ShippingAddress,
    pub quote: CheckoutQuote,
    pub payment: PaymentIntent,
    pub state: OrderState,
    pub tracking_number: Option<String>,
    pub tracking_href: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[must_use]
pub fn format_usd(cents: i64) -> String {
    format!("${}.{:02}", cents / 100, cents.unsigned_abs() % 100)
}

#[must_use]
pub fn format_usdc(micros: i64) -> String {
    format!(
        "{}.{:02} USDC",
        micros / 1_000_000,
        (micros.unsigned_abs() % 1_000_000) / 10_000
    )
}

#[cfg(test)]
mod tests {
    use super::{Cart, CartLine, Product, ShippingAddress, format_usd, format_usdc};
    use uuid::Uuid;

    #[test]
    fn money_formatting_is_integer_only() {
        assert_eq!(format_usd(12_345), "$123.45");
        assert_eq!(format_usdc(123_450_000), "123.45 USDC");
    }

    #[test]
    fn cart_totals_fixture_products() {
        let product = Product::staging_fixtures().remove(0);
        let cart = Cart {
            id: Uuid::nil(),
            lines: vec![CartLine {
                product,
                quantity: 2,
            }],
        };
        assert_eq!(cart.item_count(), 2);
        assert_eq!(cart.subtotal_cents(), 36_800);
        assert_eq!(cart.total_weight_grams(), 1_960);
    }

    #[test]
    fn us_address_validation_fails_closed() {
        let address = ShippingAddress {
            country: "CA".to_owned(),
            ..ShippingAddress::default()
        };
        let errors = address.validate_us();
        assert!(errors.iter().any(|(field, _)| field == "country"));
        assert!(errors.iter().any(|(field, _)| field == "line1"));
    }
}
