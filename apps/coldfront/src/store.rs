use std::{
    collections::{HashMap, HashSet},
    env,
    sync::Arc,
};

use chrono::{Duration, Utc};
use serde_json::json;
use sqlx::{
    PgPool, Row,
    migrate::MigrateError,
    postgres::{PgPoolOptions, PgRow},
    types::Json,
};
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::domain::{
    Cart, CartLine, CheckoutQuote, Order, OrderState, PaymentIntent, PaymentRoute, PaymentState,
    Product, ShippingAddress, ShippingQuote, TaxQuote,
};

#[derive(Debug)]
pub enum StoreError {
    Database(sqlx::Error),
    Migration(MigrateError),
    MissingDatabase,
    NotFound(&'static str),
    SoldOut,
    EmptyCart,
    CheckoutDisabled,
    DuplicateTransaction,
    InvalidState,
    InvalidRoute,
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Database(error) => write!(formatter, "database error: {error}"),
            Self::Migration(error) => write!(formatter, "database migration error: {error}"),
            Self::MissingDatabase => {
                formatter.write_str("DATABASE_URL is required outside local development")
            }
            Self::NotFound(kind) => write!(formatter, "{kind} not found"),
            Self::SoldOut => formatter.write_str("requested inventory is unavailable"),
            Self::EmptyCart => formatter.write_str("the cart is empty"),
            Self::CheckoutDisabled => {
                formatter.write_str("live checkout is disabled until tax and risk providers exist")
            }
            Self::DuplicateTransaction => {
                formatter.write_str("the transaction hash is already attached to a payment")
            }
            Self::InvalidState => formatter.write_str("the requested transition is not allowed"),
            Self::InvalidRoute => formatter.write_str("the selected payment route is unavailable"),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<sqlx::Error> for StoreError {
    fn from(value: sqlx::Error) -> Self {
        Self::Database(value)
    }
}

impl From<MigrateError> for StoreError {
    fn from(value: MigrateError) -> Self {
        Self::Migration(value)
    }
}

#[derive(Clone)]
pub struct CommerceStore {
    environment: String,
    backend: Backend,
}

#[derive(Clone)]
enum Backend {
    Memory(Arc<RwLock<MemoryState>>),
    Postgres(PgPool),
}

#[derive(Default)]
struct MemoryState {
    products: Vec<Product>,
    carts: HashMap<Uuid, HashMap<Uuid, u32>>,
    orders: HashMap<String, Order>,
    transaction_hashes: HashSet<String>,
}

impl CommerceStore {
    pub async fn connect() -> Result<Self, StoreError> {
        let environment = env::var("APP_ENV").unwrap_or_else(|_| "local".to_owned());
        let database_url = env::var("DATABASE_URL").ok().filter(|url| !url.is_empty());

        match database_url {
            Some(database_url) => {
                let pool = PgPoolOptions::new()
                    .max_connections(8)
                    .connect(&database_url)
                    .await?;
                sqlx::migrate!("../../migrations").run(&pool).await?;
                let store = Self {
                    environment,
                    backend: Backend::Postgres(pool),
                };
                store.seed_staging_if_empty().await?;
                Ok(store)
            }
            None if environment == "production" => Err(StoreError::MissingDatabase),
            None => Ok(Self {
                environment,
                backend: Backend::Memory(Arc::new(RwLock::new(MemoryState {
                    products: Product::staging_fixtures(),
                    ..MemoryState::default()
                }))),
            }),
        }
    }

    #[cfg(test)]
    #[must_use]
    pub fn memory() -> Self {
        Self {
            environment: "test".to_owned(),
            backend: Backend::Memory(Arc::new(RwLock::new(MemoryState {
                products: Product::staging_fixtures(),
                ..MemoryState::default()
            }))),
        }
    }

    #[must_use]
    pub fn environment(&self) -> &str {
        &self.environment
    }

    #[must_use]
    pub fn checkout_enabled(&self) -> bool {
        self.environment != "production"
    }

    #[must_use]
    pub fn backend_label(&self) -> &'static str {
        match self.backend {
            Backend::Memory(_) => "memory-fixture",
            Backend::Postgres(_) => "postgres",
        }
    }

    async fn seed_staging_if_empty(&self) -> Result<(), StoreError> {
        if self.environment != "staging" {
            return Ok(());
        }
        let Backend::Postgres(pool) = &self.backend else {
            return Ok(());
        };

        for product in Product::staging_fixtures() {
            sqlx::query(
                r"
                INSERT INTO products (
                    id, slug, sku, category, name, codename, summary, description,
                    image_url, price_cents, weight_grams, length_mm, width_mm,
                    height_mm, active
                )
                VALUES (
                    $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15
                )
                ON CONFLICT (id) DO NOTHING
                ",
            )
            .bind(product.id)
            .bind(&product.slug)
            .bind(&product.sku)
            .bind(&product.category)
            .bind(&product.name)
            .bind(&product.codename)
            .bind(&product.summary)
            .bind(&product.description)
            .bind(&product.image_url)
            .bind(product.price_cents)
            .bind(product.weight_grams)
            .bind(product.length_mm)
            .bind(product.width_mm)
            .bind(product.height_mm)
            .bind(product.active)
            .execute(pool)
            .await?;

            sqlx::query(
                r"
                INSERT INTO inventory (product_id, available, reserved)
                VALUES ($1, $2, 0)
                ON CONFLICT (product_id) DO NOTHING
                ",
            )
            .bind(product.id)
            .bind(product.inventory)
            .execute(pool)
            .await?;
        }

        Ok(())
    }

    pub async fn products(
        &self,
        query: &str,
        category: &str,
        sort: &str,
    ) -> Result<Vec<Product>, StoreError> {
        if self.environment == "production" {
            return Ok(Vec::new());
        }
        let mut products = match &self.backend {
            Backend::Memory(state) => state.read().await.products.clone(),
            Backend::Postgres(pool) => {
                let rows = sqlx::query(
                    r"
                    SELECT p.*, COALESCE(i.available, 0) AS inventory
                    FROM products p
                    LEFT JOIN inventory i ON i.product_id = p.id
                    WHERE p.active = TRUE
                    ",
                )
                .fetch_all(pool)
                .await?;
                rows.iter()
                    .map(product_from_row)
                    .collect::<Result<Vec<_>, _>>()?
            }
        };

        let normalized_query = query.trim().to_lowercase();
        let normalized_category = category.trim().to_lowercase();
        products.retain(|product| {
            let matches_query = normalized_query.is_empty()
                || [
                    product.name.as_str(),
                    product.codename.as_str(),
                    product.summary.as_str(),
                    product.sku.as_str(),
                ]
                .iter()
                .any(|value| value.to_lowercase().contains(&normalized_query));
            let matches_category = normalized_category.is_empty()
                || product.category.to_lowercase() == normalized_category;
            matches_query && matches_category && product.active
        });

        match sort {
            "price-asc" => products.sort_by_key(|product| product.price_cents),
            "price-desc" => {
                products.sort_by_key(|product| std::cmp::Reverse(product.price_cents));
            }
            "name" => products.sort_by(|left, right| left.name.cmp(&right.name)),
            _ => products.sort_by(|left, right| left.sku.cmp(&right.sku)),
        }
        Ok(products)
    }

    pub async fn product(&self, slug: &str) -> Result<Product, StoreError> {
        self.products("", "", "")
            .await?
            .into_iter()
            .find(|product| product.slug == slug)
            .ok_or(StoreError::NotFound("product"))
    }

    pub async fn cart(&self, cart_id: Uuid) -> Result<Cart, StoreError> {
        let lines = match &self.backend {
            Backend::Memory(state) => {
                let state = state.read().await;
                let quantities = state.carts.get(&cart_id).cloned().unwrap_or_default();
                state
                    .products
                    .iter()
                    .filter_map(|product| {
                        quantities.get(&product.id).map(|quantity| CartLine {
                            product: product.clone(),
                            quantity: *quantity,
                        })
                    })
                    .collect()
            }
            Backend::Postgres(pool) => {
                let rows = sqlx::query(
                    r"
                    SELECT p.*, i.available AS inventory, ci.quantity
                    FROM cart_items ci
                    JOIN products p ON p.id = ci.product_id
                    JOIN inventory i ON i.product_id = p.id
                    WHERE ci.cart_id = $1
                    ORDER BY p.sku
                    ",
                )
                .bind(cart_id)
                .fetch_all(pool)
                .await?;
                rows.iter()
                    .map(|row| {
                        Ok(CartLine {
                            product: product_from_row(row)?,
                            quantity: u32::try_from(row.try_get::<i32, _>("quantity")?)
                                .map_err(|_| StoreError::InvalidState)?,
                        })
                    })
                    .collect::<Result<Vec<_>, StoreError>>()?
            }
        };
        Ok(Cart { id: cart_id, lines })
    }

    pub async fn add_item(&self, cart_id: Uuid, product_id: Uuid) -> Result<(), StoreError> {
        if !self.checkout_enabled() {
            return Err(StoreError::CheckoutDisabled);
        }
        match &self.backend {
            Backend::Memory(state) => {
                let mut state = state.write().await;
                let available = state
                    .products
                    .iter()
                    .find(|product| product.id == product_id && product.active)
                    .map(|product| product.inventory)
                    .ok_or(StoreError::NotFound("product"))?;
                if available <= 0 {
                    return Err(StoreError::SoldOut);
                }
                let quantity = state
                    .carts
                    .entry(cart_id)
                    .or_default()
                    .entry(product_id)
                    .or_insert(0);
                *quantity = (*quantity + 1).min(u32::try_from(available).unwrap_or(0));
            }
            Backend::Postgres(pool) => {
                let mut transaction = pool.begin().await?;
                sqlx::query("INSERT INTO carts (id) VALUES ($1) ON CONFLICT (id) DO NOTHING")
                    .bind(cart_id)
                    .execute(&mut *transaction)
                    .await?;
                let available = sqlx::query_scalar::<_, i32>(
                    r"
                    SELECT i.available
                    FROM inventory i
                    JOIN products p ON p.id = i.product_id
                    WHERE i.product_id = $1 AND p.active = TRUE
                    FOR UPDATE
                    ",
                )
                .bind(product_id)
                .fetch_optional(&mut *transaction)
                .await?
                .ok_or(StoreError::NotFound("product"))?;
                if available <= 0 {
                    return Err(StoreError::SoldOut);
                }
                sqlx::query(
                    r"
                    INSERT INTO cart_items (cart_id, product_id, quantity)
                    VALUES ($1, $2, 1)
                    ON CONFLICT (cart_id, product_id)
                    DO UPDATE SET quantity = LEAST(cart_items.quantity + 1, $3)
                    ",
                )
                .bind(cart_id)
                .bind(product_id)
                .bind(available)
                .execute(&mut *transaction)
                .await?;
                transaction.commit().await?;
            }
        }
        Ok(())
    }

    pub async fn update_item(
        &self,
        cart_id: Uuid,
        product_id: Uuid,
        quantity: u32,
    ) -> Result<(), StoreError> {
        if quantity == 0 {
            return self.remove_item(cart_id, product_id).await;
        }
        match &self.backend {
            Backend::Memory(state) => {
                let mut state = state.write().await;
                let available = state
                    .products
                    .iter()
                    .find(|product| product.id == product_id)
                    .map(|product| product.inventory)
                    .ok_or(StoreError::NotFound("product"))?;
                if quantity > u32::try_from(available).unwrap_or(0) {
                    return Err(StoreError::SoldOut);
                }
                state
                    .carts
                    .entry(cart_id)
                    .or_default()
                    .insert(product_id, quantity);
            }
            Backend::Postgres(pool) => {
                let available = sqlx::query_scalar::<_, i32>(
                    "SELECT available FROM inventory WHERE product_id = $1",
                )
                .bind(product_id)
                .fetch_optional(pool)
                .await?
                .ok_or(StoreError::NotFound("product"))?;
                if quantity > u32::try_from(available).unwrap_or(0) {
                    return Err(StoreError::SoldOut);
                }
                sqlx::query(
                    "UPDATE cart_items SET quantity = $3 WHERE cart_id = $1 AND product_id = $2",
                )
                .bind(cart_id)
                .bind(product_id)
                .bind(i32::try_from(quantity).map_err(|_| StoreError::SoldOut)?)
                .execute(pool)
                .await?;
            }
        }
        Ok(())
    }

    pub async fn remove_item(&self, cart_id: Uuid, product_id: Uuid) -> Result<(), StoreError> {
        match &self.backend {
            Backend::Memory(state) => {
                if let Some(cart) = state.write().await.carts.get_mut(&cart_id) {
                    cart.remove(&product_id);
                }
            }
            Backend::Postgres(pool) => {
                sqlx::query("DELETE FROM cart_items WHERE cart_id = $1 AND product_id = $2")
                    .bind(cart_id)
                    .bind(product_id)
                    .execute(pool)
                    .await?;
            }
        }
        Ok(())
    }

    #[must_use]
    pub fn payment_routes(&self) -> Vec<PaymentRoute> {
        [
            ("solana-devnet", "Solana", "Devnet"),
            ("ethereum-sepolia", "Ethereum", "Sepolia"),
            ("optimism-sepolia", "Optimism", "OP Sepolia"),
        ]
        .into_iter()
        .map(|(id, network, environment)| PaymentRoute {
            id: id.to_owned(),
            network: network.to_owned(),
            asset: "USDC".to_owned(),
            environment: environment.to_owned(),
            available: self.checkout_enabled(),
        })
        .collect()
    }

    #[must_use]
    pub fn quote(cart: &Cart) -> CheckoutQuote {
        let subtotal_cents = cart.subtotal_cents();
        let shipping_cents = if subtotal_cents >= 30_000 {
            0
        } else {
            700 + cart.total_weight_grams().div_euclid(100).clamp(0, 1_500)
        };
        let taxable_cents = subtotal_cents + shipping_cents;
        let tax_cents = taxable_cents * 725 / 10_000;
        CheckoutQuote {
            subtotal_cents,
            shipping: ShippingQuote {
                carrier: "USPS".to_owned(),
                service: "Ground Advantage / staging fixture".to_owned(),
                amount_cents: shipping_cents,
                estimated_days: "3–5 business days".to_owned(),
                fixture: true,
            },
            tax: TaxQuote {
                amount_cents: tax_cents,
                source: "Provider-neutral staging fixture / 7.25%".to_owned(),
                fixture: true,
            },
            total_cents: taxable_cents + tax_cents,
        }
    }

    // Keeping the reservation, quote, intent, and audit writes together makes
    // the atomic checkout boundary easier to review than splitting the
    // transaction across helpers.
    #[allow(clippy::too_many_lines)]
    pub async fn create_order(
        &self,
        cart_id: Uuid,
        address: ShippingAddress,
        route_id: &str,
    ) -> Result<Order, StoreError> {
        if !self.checkout_enabled() {
            return Err(StoreError::CheckoutDisabled);
        }
        let cart = self.cart(cart_id).await?;
        if cart.lines.is_empty() {
            return Err(StoreError::EmptyCart);
        }
        let route = self
            .payment_routes()
            .into_iter()
            .find(|route| route.id == route_id && route.available)
            .ok_or(StoreError::InvalidRoute)?;
        let quote = Self::quote(&cart);
        let order_uuid = Uuid::new_v4();
        let payment_uuid = Uuid::new_v4();
        let order_public_id = public_id("CF");
        let payment_public_id = public_id("PAY");
        let recipient = format!(
            "STAGING_{}_TREASURY_NOT_FOR_VALUE",
            route.network.to_uppercase()
        );
        let expires_at = Utc::now() + Duration::minutes(30);
        let order = Order {
            public_id: order_public_id.clone(),
            cart: cart.clone(),
            address,
            quote,
            payment: PaymentIntent {
                public_id: payment_public_id.clone(),
                route: route.clone(),
                amount_usdc_micros: Self::quote(&cart).total_usdc_micros(),
                recipient: recipient.clone(),
                state: PaymentState::AwaitingWallet,
                transaction_hash: None,
                expires_at,
            },
            state: OrderState::AwaitingPayment,
            tracking_number: None,
            tracking_href: None,
            created_at: Utc::now(),
        };

        match &self.backend {
            Backend::Memory(state) => {
                let mut state = state.write().await;
                for line in &cart.lines {
                    let product = state
                        .products
                        .iter_mut()
                        .find(|product| product.id == line.product.id)
                        .ok_or(StoreError::NotFound("product"))?;
                    let requested =
                        i32::try_from(line.quantity).map_err(|_| StoreError::SoldOut)?;
                    if product.inventory < requested {
                        return Err(StoreError::SoldOut);
                    }
                    product.inventory -= requested;
                }
                state.carts.remove(&cart_id);
                state.orders.insert(order_public_id, order.clone());
            }
            Backend::Postgres(pool) => {
                let mut transaction = pool.begin().await?;
                sqlx::query(
                    r"
                    INSERT INTO orders (id, public_id, cart_id, state, payload)
                    VALUES ($1, $2, $3, $4, $5)
                    ",
                )
                .bind(order_uuid)
                .bind(&order.public_id)
                .bind(cart_id)
                .bind(order.state.as_str())
                .bind(Json(order.clone()))
                .execute(&mut *transaction)
                .await?;

                for line in &cart.lines {
                    let quantity = i32::try_from(line.quantity).map_err(|_| StoreError::SoldOut)?;
                    let result = sqlx::query(
                        r"
                        UPDATE inventory
                        SET available = available - $2,
                            reserved = reserved + $2,
                            updated_at = NOW()
                        WHERE product_id = $1 AND available >= $2
                        ",
                    )
                    .bind(line.product.id)
                    .bind(quantity)
                    .execute(&mut *transaction)
                    .await?;
                    if result.rows_affected() != 1 {
                        return Err(StoreError::SoldOut);
                    }
                    sqlx::query(
                        r"
                        INSERT INTO inventory_reservations (
                            id, order_id, product_id, quantity, state, expires_at
                        )
                        VALUES ($1, $2, $3, $4, 'active', $5)
                        ",
                    )
                    .bind(Uuid::new_v4())
                    .bind(order_uuid)
                    .bind(line.product.id)
                    .bind(quantity)
                    .bind(expires_at)
                    .execute(&mut *transaction)
                    .await?;
                }

                sqlx::query(
                    r"
                    INSERT INTO checkout_quotes (
                        id, cart_id, subtotal_cents, shipping_cents, tax_cents,
                        total_cents, payload, expires_at
                    )
                    VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
                    ",
                )
                .bind(Uuid::new_v4())
                .bind(cart_id)
                .bind(order.quote.subtotal_cents)
                .bind(order.quote.shipping.amount_cents)
                .bind(order.quote.tax.amount_cents)
                .bind(order.quote.total_cents)
                .bind(Json(order.quote.clone()))
                .bind(expires_at)
                .execute(&mut *transaction)
                .await?;

                sqlx::query(
                    r"
                    INSERT INTO payment_intents (
                        id, public_id, order_id, route_id, network, asset,
                        amount_atomic, recipient, state, expires_at
                    )
                    VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
                    ",
                )
                .bind(payment_uuid)
                .bind(&payment_public_id)
                .bind(order_uuid)
                .bind(&route.id)
                .bind(&route.network)
                .bind(&route.asset)
                .bind(order.payment.amount_usdc_micros)
                .bind(&recipient)
                .bind(order.payment.state.as_str())
                .bind(expires_at)
                .execute(&mut *transaction)
                .await?;

                sqlx::query("DELETE FROM cart_items WHERE cart_id = $1")
                    .bind(cart_id)
                    .execute(&mut *transaction)
                    .await?;
                insert_audit(
                    &mut transaction,
                    "order",
                    &order.public_id,
                    "created",
                    json!({ "route": route.id, "fixture": true }),
                )
                .await?;
                transaction.commit().await?;
            }
        }

        Ok(order)
    }

    pub async fn order(&self, public_id: &str) -> Result<Order, StoreError> {
        match &self.backend {
            Backend::Memory(state) => state
                .read()
                .await
                .orders
                .get(public_id)
                .cloned()
                .ok_or(StoreError::NotFound("order")),
            Backend::Postgres(pool) => {
                let row = sqlx::query("SELECT payload FROM orders WHERE public_id = $1")
                    .bind(public_id)
                    .fetch_optional(pool)
                    .await?
                    .ok_or(StoreError::NotFound("order"))?;
                let Json(order): Json<Order> = row.try_get("payload")?;
                Ok(order)
            }
        }
    }

    pub async fn orders(&self) -> Result<Vec<Order>, StoreError> {
        let mut orders = match &self.backend {
            Backend::Memory(state) => state.read().await.orders.values().cloned().collect(),
            Backend::Postgres(pool) => {
                let rows =
                    sqlx::query("SELECT payload FROM orders ORDER BY created_at DESC LIMIT 100")
                        .fetch_all(pool)
                        .await?;
                rows.into_iter()
                    .map(|row| {
                        let Json(order): Json<Order> = row.try_get("payload")?;
                        Ok(order)
                    })
                    .collect::<Result<Vec<_>, StoreError>>()?
            }
        };
        orders.sort_by_key(|order| std::cmp::Reverse(order.created_at));
        Ok(orders)
    }

    pub async fn simulate_payment(
        &self,
        public_id: &str,
        transaction_hash: &str,
    ) -> Result<Order, StoreError> {
        if !transaction_hash.starts_with("test_") {
            return Err(StoreError::InvalidState);
        }
        match &self.backend {
            Backend::Memory(state) => {
                let mut state = state.write().await;
                if state.transaction_hashes.contains(transaction_hash) {
                    return Err(StoreError::DuplicateTransaction);
                }
                state.transaction_hashes.insert(transaction_hash.to_owned());
                let order = state
                    .orders
                    .get_mut(public_id)
                    .ok_or(StoreError::NotFound("order"))?;
                if order.state != OrderState::AwaitingPayment {
                    return Err(StoreError::InvalidState);
                }
                order.payment.state = PaymentState::Paid;
                order.payment.transaction_hash = Some(transaction_hash.to_owned());
                order.state = OrderState::FulfillmentReview;
                Ok(order.clone())
            }
            Backend::Postgres(pool) => {
                let mut transaction = pool.begin().await?;
                let row =
                    sqlx::query("SELECT id, payload FROM orders WHERE public_id = $1 FOR UPDATE")
                        .bind(public_id)
                        .fetch_optional(&mut *transaction)
                        .await?
                        .ok_or(StoreError::NotFound("order"))?;
                let order_id: Uuid = row.try_get("id")?;
                let Json(mut order): Json<Order> = row.try_get("payload")?;
                if order.state != OrderState::AwaitingPayment {
                    return Err(StoreError::InvalidState);
                }
                let duplicate = sqlx::query_scalar::<_, i64>(
                    "SELECT COUNT(*) FROM payment_intents WHERE transaction_hash = $1",
                )
                .bind(transaction_hash)
                .fetch_one(&mut *transaction)
                .await?;
                if duplicate > 0 {
                    return Err(StoreError::DuplicateTransaction);
                }
                order.payment.state = PaymentState::Paid;
                order.payment.transaction_hash = Some(transaction_hash.to_owned());
                order.state = OrderState::FulfillmentReview;
                sqlx::query(
                    r"
                    UPDATE payment_intents
                    SET state = 'paid', transaction_hash = $2, updated_at = NOW()
                    WHERE order_id = $1
                    ",
                )
                .bind(order_id)
                .bind(transaction_hash)
                .execute(&mut *transaction)
                .await?;
                sqlx::query(
                    "UPDATE orders SET state = $2, payload = $3, updated_at = NOW() WHERE id = $1",
                )
                .bind(order_id)
                .bind(order.state.as_str())
                .bind(Json(order.clone()))
                .execute(&mut *transaction)
                .await?;
                sqlx::query(
                    r"
                    UPDATE inventory_reservations
                    SET state = 'committed'
                    WHERE order_id = $1 AND state = 'active'
                    ",
                )
                .bind(order_id)
                .execute(&mut *transaction)
                .await?;
                insert_audit(
                    &mut transaction,
                    "payment",
                    &order.payment.public_id,
                    "staging_confirmed",
                    json!({ "transaction_hash": transaction_hash }),
                )
                .await?;
                transaction.commit().await?;
                Ok(order)
            }
        }
    }

    pub async fn approve_label(&self, public_id: &str) -> Result<Order, StoreError> {
        match &self.backend {
            Backend::Memory(state) => {
                let mut state = state.write().await;
                let order = state
                    .orders
                    .get_mut(public_id)
                    .ok_or(StoreError::NotFound("order"))?;
                approve_fixture_label(order)?;
                Ok(order.clone())
            }
            Backend::Postgres(pool) => {
                let mut transaction = pool.begin().await?;
                let row =
                    sqlx::query("SELECT id, payload FROM orders WHERE public_id = $1 FOR UPDATE")
                        .bind(public_id)
                        .fetch_optional(&mut *transaction)
                        .await?
                        .ok_or(StoreError::NotFound("order"))?;
                let order_id: Uuid = row.try_get("id")?;
                let Json(mut order): Json<Order> = row.try_get("payload")?;
                approve_fixture_label(&mut order)?;
                sqlx::query(
                    "UPDATE orders SET state = $2, payload = $3, updated_at = NOW() WHERE id = $1",
                )
                .bind(order_id)
                .bind(order.state.as_str())
                .bind(Json(order.clone()))
                .execute(&mut *transaction)
                .await?;
                sqlx::query(
                    r"
                    INSERT INTO fulfillments (
                        id, order_id, carrier, service, state, tracking_number,
                        label_reference, payload
                    )
                    VALUES ($1, $2, 'USPS', 'Ground Advantage', 'label_purchased', $3, $4, $5)
                    ON CONFLICT (order_id) DO NOTHING
                    ",
                )
                .bind(Uuid::new_v4())
                .bind(order_id)
                .bind(&order.tracking_number)
                .bind(format!("TEM-LABEL-{}", order.public_id))
                .bind(Json(json!({ "fixture": true, "environment": "TEM" })))
                .execute(&mut *transaction)
                .await?;
                insert_audit(
                    &mut transaction,
                    "fulfillment",
                    &order.public_id,
                    "fixture_label_approved",
                    json!({ "carrier": "USPS", "environment": "TEM" }),
                )
                .await?;
                transaction.commit().await?;
                Ok(order)
            }
        }
    }

    pub async fn health(&self) -> Result<(), StoreError> {
        if let Backend::Postgres(pool) = &self.backend {
            sqlx::query("SELECT 1").execute(pool).await?;
        }
        Ok(())
    }
}

fn product_from_row(row: &PgRow) -> Result<Product, StoreError> {
    Ok(Product {
        id: row.try_get("id")?,
        slug: row.try_get("slug")?,
        sku: row.try_get("sku")?,
        category: row.try_get("category")?,
        name: row.try_get("name")?,
        codename: row.try_get("codename")?,
        summary: row.try_get("summary")?,
        description: row.try_get("description")?,
        image_url: row.try_get("image_url")?,
        price_cents: row.try_get("price_cents")?,
        inventory: row.try_get("inventory")?,
        weight_grams: row.try_get("weight_grams")?,
        length_mm: row.try_get("length_mm")?,
        width_mm: row.try_get("width_mm")?,
        height_mm: row.try_get("height_mm")?,
        active: row.try_get("active")?,
    })
}

fn public_id(prefix: &str) -> String {
    let value = Uuid::new_v4().simple().to_string().to_uppercase();
    format!("{prefix}-{}", &value[..10])
}

fn approve_fixture_label(order: &mut Order) -> Result<(), StoreError> {
    if order.state != OrderState::FulfillmentReview {
        return Err(StoreError::InvalidState);
    }
    let suffix = order.public_id.replace('-', "");
    let tracking = format!("TEM{}", &suffix[..suffix.len().min(12)]);
    order.state = OrderState::LabelPurchased;
    order.tracking_number = Some(tracking.clone());
    order.tracking_href = Some(format!(
        "https://tools.usps.com/go/TrackConfirmAction?tLabels={tracking}"
    ));
    Ok(())
}

async fn insert_audit(
    transaction: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    aggregate_type: &str,
    aggregate_id: &str,
    action: &str,
    payload: serde_json::Value,
) -> Result<(), StoreError> {
    sqlx::query(
        r"
        INSERT INTO audit_events (id, aggregate_type, aggregate_id, action, payload)
        VALUES ($1, $2, $3, $4, $5)
        ",
    )
    .bind(Uuid::new_v4())
    .bind(aggregate_type)
    .bind(aggregate_id)
    .bind(action)
    .bind(Json(payload))
    .execute(&mut **transaction)
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::{Backend, CommerceStore, MemoryState, StoreError};
    use crate::domain::{OrderState, Product, ShippingAddress};
    use tokio::sync::RwLock;
    use uuid::Uuid;

    fn address() -> ShippingAddress {
        ShippingAddress {
            name: "Morgan Field".to_owned(),
            email: "morgan@example.com".to_owned(),
            phone: "2125550142".to_owned(),
            line1: "120 Lafayette Street".to_owned(),
            line2: String::new(),
            city: "New York".to_owned(),
            region: "NY".to_owned(),
            postal_code: "10013".to_owned(),
            country: "US".to_owned(),
        }
    }

    #[tokio::test]
    async fn staging_checkout_reserves_inventory_and_rejects_replay() {
        let store = CommerceStore::memory();
        let cart_id = Uuid::new_v4();
        let product = store.product("dead-drop-sling").await.unwrap();
        store.add_item(cart_id, product.id).await.unwrap();
        let order = store
            .create_order(cart_id, address(), "solana-devnet")
            .await
            .unwrap();
        assert_eq!(order.state, OrderState::AwaitingPayment);
        assert!(store.cart(cart_id).await.unwrap().lines.is_empty());

        let paid = store
            .simulate_payment(&order.public_id, "test_signature_001")
            .await
            .unwrap();
        assert_eq!(paid.state, OrderState::FulfillmentReview);

        let replay = store
            .simulate_payment(&order.public_id, "test_signature_001")
            .await;
        assert!(matches!(
            replay,
            Err(StoreError::DuplicateTransaction | StoreError::InvalidState)
        ));
    }

    #[tokio::test]
    async fn label_purchase_needs_payment_and_is_single_use() {
        let store = CommerceStore::memory();
        let cart_id = Uuid::new_v4();
        let product = store.product("one-time-pad-notebook").await.unwrap();
        store.add_item(cart_id, product.id).await.unwrap();
        let order = store
            .create_order(cart_id, address(), "ethereum-sepolia")
            .await
            .unwrap();
        assert!(matches!(
            store.approve_label(&order.public_id).await,
            Err(StoreError::InvalidState)
        ));
        store
            .simulate_payment(&order.public_id, "test_hash_label")
            .await
            .unwrap();
        let labeled = store.approve_label(&order.public_id).await.unwrap();
        assert_eq!(labeled.state, OrderState::LabelPurchased);
        assert!(matches!(
            store.approve_label(&order.public_id).await,
            Err(StoreError::InvalidState)
        ));
    }

    #[tokio::test]
    async fn production_hides_seeded_rows_and_rejects_cart_writes() {
        let store = CommerceStore {
            environment: "production".to_owned(),
            backend: Backend::Memory(Arc::new(RwLock::new(MemoryState {
                products: Product::staging_fixtures(),
                ..MemoryState::default()
            }))),
        };
        let product_id = Product::staging_fixtures()[0].id;

        assert!(
            store
                .products("", "", "field-order")
                .await
                .expect("catalog lookup")
                .is_empty()
        );
        assert!(matches!(
            store.add_item(Uuid::new_v4(), product_id).await,
            Err(StoreError::CheckoutDisabled)
        ));
    }
}
