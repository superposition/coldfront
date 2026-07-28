use coldfront_ui::components::{
    cart_line_item::{CartLineItem, cart_line_item},
    catalog_filter_bar::{CatalogFilterOption, catalog_filter_bar},
    order_receipt::{OrderReceipt, ReceiptLine, order_receipt},
    order_totals::{TotalLine, TotalLineTone, order_totals},
    payment_route_selector::{PaymentRouteOption, payment_route_selector},
    payment_status::{
        PaymentState as BlockPaymentState, PaymentStatus as BlockPaymentStatus, payment_status,
    },
    product_card::{ProductAvailability, ProductCard, product_card},
    shipping_address_form::{ShippingAddress as BlockShippingAddress, shipping_address_form},
};
use serde::Deserialize;
use topcoat::{
    Error, Result,
    context::{Cx, app_context},
    cookie::{Cookies, SameSite, private_cookies},
    router::{
        Form, SeeOther, bad_request, internal_server_error, not_found, page, path_param,
        query_params, route, see_other,
    },
    view::{attributes, component, view},
};
use uuid::Uuid;

use crate::{
    domain::{
        Cart, CheckoutQuote, OrderState, PaymentState, Product, ShippingAddress, format_usd,
        format_usdc,
    },
    store::{CommerceStore, StoreError},
};

const CART_COOKIE: &str = "cf_cart";
const CSRF_COOKIE: &str = "cf_csrf";
const ADDRESS_COOKIE: &str = "cf_checkout_address";

#[query_params(error = bad_request)]
struct ShopQuery {
    q: Option<String>,
    category: Option<String>,
    sort: Option<String>,
}

#[path_param]
struct Slug(str);

#[path_param]
struct OrderId(str);

#[derive(Debug, Deserialize)]
pub struct AddItemForm {
    product_id: Uuid,
    csrf_token: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateItemForm {
    product_id: Uuid,
    quantity: Option<u32>,
    intent: String,
    csrf_token: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct AddressForm {
    name: String,
    email: String,
    phone: String,
    line1: String,
    #[serde(default)]
    line2: String,
    city: String,
    region: String,
    postal_code: String,
    country: String,
    csrf_token: String,
}

#[derive(Debug, Deserialize)]
pub struct PaymentRouteForm {
    route_id: String,
    csrf_token: String,
}

#[derive(Debug, Deserialize)]
pub struct MutationForm {
    csrf_token: String,
}

fn store(cx: &Cx) -> &CommerceStore {
    app_context(cx)
}

fn store_error(error: StoreError) -> Error {
    match error {
        StoreError::NotFound(_) => not_found().into(),
        StoreError::SoldOut
        | StoreError::EmptyCart
        | StoreError::CheckoutDisabled
        | StoreError::DuplicateTransaction
        | StoreError::InvalidState
        | StoreError::InvalidRoute => bad_request(error.to_string()).into(),
        _ => internal_server_error(error).into(),
    }
}

fn cookie_secure(cx: &Cx) -> bool {
    !matches!(store(cx).environment(), "local" | "test")
}

fn private_cookie(cx: &Cx, name: &str) -> Option<String> {
    private_cookies(cx)
        .get(name)
        .map(|cookie| cookie.value().to_owned())
}

fn set_private_cookie(cx: &Cx, name: &'static str, value: String) {
    private_cookies(cx)
        .default_http_only(true)
        .default_same_site(SameSite::Lax)
        .default_secure(cookie_secure(cx))
        .default_path("/")
        .add((name, value));
}

fn cart_id(cx: &Cx) -> Uuid {
    if let Some(id) = private_cookie(cx, CART_COOKIE).and_then(|value| Uuid::parse_str(&value).ok())
    {
        return id;
    }
    let id = Uuid::new_v4();
    set_private_cookie(cx, CART_COOKIE, id.to_string());
    id
}

fn csrf_token(cx: &Cx) -> String {
    if let Some(token) = private_cookie(cx, CSRF_COOKIE) {
        return token;
    }
    let token = Uuid::new_v4().simple().to_string();
    set_private_cookie(cx, CSRF_COOKIE, token.clone());
    token
}

fn verify_csrf(cx: &Cx, submitted: &str) -> Result<()> {
    let expected = private_cookie(cx, CSRF_COOKIE)
        .ok_or_else(|| bad_request("the form expired; reload and try again"))?;
    if expected != submitted {
        return Err(bad_request("the form could not be verified; reload and try again").into());
    }
    Ok(())
}

fn write_address(cx: &Cx, address: &ShippingAddress) -> Result<()> {
    let encoded = serde_json::to_string(address).map_err(internal_server_error)?;
    set_private_cookie(cx, ADDRESS_COOKIE, encoded);
    Ok(())
}

fn read_address(cx: &Cx) -> Option<ShippingAddress> {
    private_cookie(cx, ADDRESS_COOKIE)
        .and_then(|value| serde_json::from_str::<ShippingAddress>(&value).ok())
}

fn availability(product: &Product) -> ProductAvailability {
    match product.inventory {
        0 => ProductAvailability::SoldOut,
        1..=3 => ProductAvailability::LowStock,
        _ => ProductAvailability::Available,
    }
}

fn totals_for_cart(cart: &Cart) -> Vec<TotalLine> {
    vec![
        TotalLine::new(
            format!("{} field item(s)", cart.item_count()),
            format_usd(cart.subtotal_cents()),
            TotalLineTone::Standard,
        ),
        TotalLine::new(
            "Shipping and tax",
            "Calculated at checkout",
            TotalLineTone::Muted,
        ),
        TotalLine::new(
            "Subtotal",
            format_usd(cart.subtotal_cents()),
            TotalLineTone::Emphasis,
        ),
    ]
}

fn totals_for_quote(quote: &CheckoutQuote) -> Vec<TotalLine> {
    vec![
        TotalLine::new(
            "Field kit",
            format_usd(quote.subtotal_cents),
            TotalLineTone::Standard,
        ),
        TotalLine::new(
            format!(
                "{} · {}",
                quote.shipping.carrier, quote.shipping.estimated_days
            ),
            format_usd(quote.shipping.amount_cents),
            TotalLineTone::Standard,
        ),
        TotalLine::new(
            "Estimated tax · staging fixture",
            format_usd(quote.tax.amount_cents),
            TotalLineTone::Muted,
        ),
        TotalLine::new(
            "Total",
            format_usd(quote.total_cents),
            TotalLineTone::Emphasis,
        ),
    ]
}

fn block_address(address: &ShippingAddress) -> BlockShippingAddress {
    BlockShippingAddress {
        name: address.name.clone(),
        email: address.email.clone(),
        phone: address.phone.clone(),
        line1: address.line1.clone(),
        line2: address.line2.clone(),
        city: address.city.clone(),
        region: address.region.clone(),
        postal_code: address.postal_code.clone(),
        country_code: "US".to_owned(),
        country_label: "United States / staging only".to_owned(),
    }
}

fn payment_state(state: PaymentState) -> BlockPaymentState {
    match state {
        PaymentState::AwaitingWallet => BlockPaymentState::AwaitingWallet,
        PaymentState::AwaitingTransfer => BlockPaymentState::AwaitingTransfer,
        PaymentState::Confirming => BlockPaymentState::Confirming,
        PaymentState::Paid => BlockPaymentState::Paid,
        PaymentState::Expired => BlockPaymentState::Expired,
        PaymentState::Canceled => BlockPaymentState::Canceled,
        PaymentState::ManualReview => BlockPaymentState::ManualReview,
    }
}

#[component]
async fn store_header(cart_count: u32) -> Result {
    view! {
        <header class="cf-store-header">
            <a class="cf-wordmark" href="/">
                <span>"CF"</span>
                <strong>"COLD FRONT SUPPLY"</strong>
            </a>
            <nav aria-label="Store">
                <a href="/shop">"Field gear"</a>
                <a href="/cart">
                    "Loadout "
                    <span class="cf-cart-count">(cart_count)</span>
                </a>
                <a href="/ops/orders">"Ops"</a>
            </nav>
        </header>
    }
}

#[component]
async fn commerce_intro(kicker: String, title: String, copy: String) -> Result {
    view! {
        <section class="cf-store-hero">
            <p class="cf-kicker">(kicker)</p>
            <h1>(title)</h1>
            <p>(copy)</p>
        </section>
    }
}

#[page("/shop")]
pub async fn shop(cx: &Cx) -> Result {
    let query = query_params::<ShopQuery>(cx)?;
    let q = query.q.as_deref().unwrap_or_default();
    let category = query.category.as_deref().unwrap_or_default();
    let sort = query.sort.as_deref().unwrap_or("field-order");
    let products = store(cx)
        .products(q, category, sort)
        .await
        .map_err(store_error)?;
    let cart = store(cx).cart(cart_id(cx)).await.map_err(store_error)?;
    let csrf = csrf_token(cx);
    let categories = ["", "Apparel", "Carry", "Desk"]
        .into_iter()
        .map(|value| {
            CatalogFilterOption::new(
                value,
                if value.is_empty() { "All gear" } else { value },
                category == value,
            )
        })
        .collect::<Vec<_>>();
    let sorts = [
        ("field-order", "Field order"),
        ("price-asc", "Price: low first"),
        ("price-desc", "Price: high first"),
        ("name", "Codename"),
    ]
    .into_iter()
    .map(|(value, label)| CatalogFilterOption::new(value, label, sort == value))
    .collect::<Vec<_>>();

    view! {
        <main class="cf-commerce">
            store_header(cart_count: cart.item_count())
            commerce_intro(
                kicker: "QUARTERMASTER / UNCLASSIFIED STAGING".to_owned(),
                title: "Gear for compromised conditions.".to_owned(),
                copy: "Fictional field equipment for a pretend spy game. Nothing here is live inventory and no real-value payment is enabled.".to_owned()
            )
            <section class="cf-catalog" aria-labelledby="catalog-title">
                <div class="cf-section-heading">
                    <p class="cf-kicker">"AVAILABLE ASSETS"</p>
                    <h2 id="catalog-title">"Build the loadout"</h2>
                    <p>
                        (products.len())
                        " result(s) · "
                        (store(cx).backend_label())
                    </p>
                </div>
                catalog_filter_bar(
                    action: "/shop",
                    query: q,
                    categories: categories,
                    sorts: sorts,
                    attrs: attributes! { class="cf-filter-bar" }
                )
                <div class="cf-product-grid">
                    for product in products {
                        product_card(
                            product: ProductCard {
                                href: format!("/products/{}", product.slug),
                                image_src: product.image_url.clone(),
                                image_alt: format!("{} product staging placeholder", product.name),
                                eyebrow: Some(format!("{} · {}", product.codename, product.sku)),
                                title: product.name.clone(),
                                summary: product.summary.clone(),
                                price: product.price(),
                                compare_at_price: None,
                                availability: availability(&product),
                            },
                            add_action: Some("/cart/items".to_owned()),
                            attrs: attributes! { class="cf-product-card" },
                            <input type="hidden" name="product_id" value=(product.id.to_string())>
                            <input type="hidden" name="csrf_token" value=(csrf.as_str())>
                        )
                    }
                </div>
            </section>
        </main>
    }
}

#[page("/products/{slug}")]
pub async fn product_page(cx: &Cx) -> Result {
    let slug = path_param::<Slug>(cx);
    let product = store(cx).product(slug).await.map_err(store_error)?;
    let cart = store(cx).cart(cart_id(cx)).await.map_err(store_error)?;
    let csrf = csrf_token(cx);

    view! {
        <main class="cf-commerce">
            store_header(cart_count: cart.item_count())
            <section class="cf-product-detail">
                <div class="cf-product-mark" aria-hidden="true">
                    <span>(product.sku.as_str())</span>
                    <strong>(product.codename.as_str())</strong>
                </div>
                <div class="cf-product-copy">
                    <p class="cf-kicker">"EQUIPMENT DOSSIER"</p>
                    <h1>(product.name.as_str())</h1>
                    <p class="cf-lede">(product.summary.as_str())</p>
                    <p>(product.description.as_str())</p>
                    <dl class="cf-specs">
                        <div><dt>"Price"</dt><dd>(product.price())</dd></div>
                        <div><dt>"Mass"</dt><dd>(product.weight_grams)" g"</dd></div>
                        <div><dt>"Stock"</dt><dd>(product.inventory.max(0))" units"</dd></div>
                        <div><dt>"Status"</dt><dd>(availability(&product).label())</dd></div>
                    </dl>
                    <form method="post" action="/cart/items" class="cf-inline-action">
                        <input type="hidden" name="product_id" value=(product.id.to_string())>
                        <input type="hidden" name="csrf_token" value=(csrf)>
                        match availability(&product).can_purchase() {
                            true => <button type="submit">"Add to loadout"</button>,
                            false => <button type="button" disabled="">"Asset unavailable"</button>,
                        }
                        <a href="/shop">"Return to quartermaster"</a>
                    </form>
                </div>
            </section>
        </main>
    }
}

#[route(POST "/cart/items")]
pub async fn add_item(cx: &Cx, Form(input): Form<AddItemForm>) -> Result<SeeOther> {
    verify_csrf(cx, &input.csrf_token)?;
    store(cx)
        .add_item(cart_id(cx), input.product_id)
        .await
        .map_err(store_error)?;
    Ok(see_other("/cart"))
}

#[page("/cart")]
pub async fn cart_page(cx: &Cx) -> Result {
    let cart = store(cx).cart(cart_id(cx)).await.map_err(store_error)?;
    let csrf = csrf_token(cx);

    view! {
        <main class="cf-commerce">
            store_header(cart_count: cart.item_count())
            commerce_intro(
                kicker: "LOADOUT / GUEST CART".to_owned(),
                title: "Check every asset before extraction.".to_owned(),
                copy: "Your loadout is held in an encrypted browser cookie. Sign-in stays optional for public browsing and guest checkout.".to_owned()
            )
            match cart.lines.is_empty() {
                true => <section class="cf-empty-state">
                    <p class="cf-kicker">"NO ASSETS ASSIGNED"</p>
                    <h2>"Your loadout is empty."</h2>
                    <p>"Return to the quartermaster and select the equipment the mission requires."</p>
                    <a class="cf-primary-link" href="/shop">"Open field gear"</a>
                </section>,
                false => <section class="cf-cart-layout">
                    <div class="cf-cart-lines">
                        for line in cart.lines.iter() {
                            cart_line_item(
                                item: CartLineItem {
                                    image_src: line.product.image_url.clone(),
                                    image_alt: format!("{} product staging placeholder", line.product.name),
                                    title: line.product.name.clone(),
                                    variant: Some(format!("{} · {}", line.product.codename, line.product.sku)),
                                    unit_price: line.product.price(),
                                    line_total: format_usd(line.line_total_cents()),
                                    quantity: line.quantity,
                                    max_quantity: u32::try_from(line.product.inventory.max(1)).unwrap_or(1),
                                },
                                action: "/cart/items/update",
                                id_prefix: format!("line-{}", line.product.id),
                                attrs: attributes! { class="cf-cart-line" },
                                <input type="hidden" name="product_id" value=(line.product.id.to_string())>
                                <input type="hidden" name="csrf_token" value=(csrf.as_str())>
                            )
                        }
                    </div>
                    <aside>
                        order_totals(
                            lines: totals_for_cart(&cart),
                            action: Some("/checkout".to_owned()),
                            action_label: "Begin checkout",
                            attrs: attributes! { class="cf-order-totals" },
                            <p class="cf-fixture-note">
                                "Staging only · no real payment or postage"
                            </p>
                        )
                    </aside>
                </section>,
            }
        </main>
    }
}

#[route(POST "/cart/items/update")]
pub async fn update_item(cx: &Cx, Form(input): Form<UpdateItemForm>) -> Result<SeeOther> {
    verify_csrf(cx, &input.csrf_token)?;
    match input.intent.as_str() {
        "update" => {
            store(cx)
                .update_item(cart_id(cx), input.product_id, input.quantity.unwrap_or(1))
                .await
                .map_err(store_error)?;
        }
        "remove" => {
            store(cx)
                .remove_item(cart_id(cx), input.product_id)
                .await
                .map_err(store_error)?;
        }
        _ => return Err(bad_request("unknown cart action").into()),
    }
    Ok(see_other("/cart"))
}

#[page("/checkout")]
pub async fn checkout(cx: &Cx) -> Result {
    let cart = store(cx).cart(cart_id(cx)).await.map_err(store_error)?;
    if cart.lines.is_empty() {
        return Err(bad_request("add an item before checkout").into());
    }
    let address = read_address(cx).unwrap_or_else(|| ShippingAddress {
        country: "US".to_owned(),
        ..ShippingAddress::default()
    });
    let quote = CommerceStore::quote(&cart);
    let csrf = csrf_token(cx);

    view! {
        <main class="cf-commerce">
            store_header(cart_count: cart.item_count())
            commerce_intro(
                kicker: "CHECKOUT / 01 ADDRESS".to_owned(),
                title: "Name the extraction point.".to_owned(),
                copy: "US shipping only in this staging exercise. Rates and tax are deterministic fixtures so the workflow can be reviewed without spending money.".to_owned()
            )
            <section class="cf-checkout-grid">
                <div class="cf-commerce-panel">
                    <p class="cf-kicker">"DELIVERY COORDINATES"</p>
                    <h2>"Shipping address"</h2>
                    shipping_address_form(
                        action: "/checkout/address",
                        address: block_address(&address),
                        errors: Vec::new(),
                        id_prefix: "checkout",
                        submit_label: "Review payment routes",
                        attrs: attributes! { class="cf-address-form" },
                        <input type="hidden" name="csrf_token" value=(csrf)>
                    )
                </div>
                <aside>
                    order_totals(
                        lines: totals_for_quote(&quote),
                        attrs: attributes! { class="cf-order-totals" },
                        <p class="cf-fixture-note">
                            "USPS and tax values are review fixtures. Provider boundaries remain host-owned."
                        </p>
                    )
                </aside>
            </section>
        </main>
    }
}

#[route(POST "/checkout/address")]
pub async fn save_address(cx: &Cx, Form(input): Form<AddressForm>) -> Result<SeeOther> {
    verify_csrf(cx, &input.csrf_token)?;
    let address = ShippingAddress {
        name: input.name,
        email: input.email,
        phone: input.phone,
        line1: input.line1,
        line2: input.line2,
        city: input.city,
        region: input.region,
        postal_code: input.postal_code,
        country: input.country,
    };
    let errors = address.validate_us();
    if let Some((_, message)) = errors.first() {
        return Err(bad_request(message.clone()).into());
    }
    write_address(cx, &address)?;
    Ok(see_other("/checkout/payment"))
}

#[page("/checkout/payment")]
pub async fn payment_routes(cx: &Cx) -> Result {
    let cart = store(cx).cart(cart_id(cx)).await.map_err(store_error)?;
    if cart.lines.is_empty() {
        return Err(bad_request("add an item before checkout").into());
    }
    let address = read_address(cx)
        .ok_or_else(|| bad_request("enter a shipping address before choosing payment"))?;
    let quote = CommerceStore::quote(&cart);
    let routes = store(cx)
        .payment_routes()
        .into_iter()
        .enumerate()
        .map(|(index, route)| PaymentRouteOption {
            id: route.id,
            network: format!("{} · {}", route.network, route.environment),
            asset: route.asset,
            amount: format_usdc(quote.total_usdc_micros()),
            fee: "Network fee shown by wallet".to_owned(),
            timing: "Staging simulation".to_owned(),
            available: route.available,
            selected: index == 0,
            unavailable_reason: (!route.available).then(|| "Disabled by host policy".to_owned()),
        })
        .collect::<Vec<_>>();
    let csrf = csrf_token(cx);

    view! {
        <main class="cf-commerce">
            store_header(cart_count: cart.item_count())
            commerce_intro(
                kicker: "CHECKOUT / 02 PAYMENT ROUTE".to_owned(),
                title: "Choose the channel.".to_owned(),
                copy: "Every route is a public test network. Reown wallet connection and direct USDC verification stay behind staging credentials; this review build never requests a real transfer.".to_owned()
            )
            <section class="cf-checkout-grid">
                <div class="cf-commerce-panel">
                    <p class="cf-kicker">"TESTNET CHANNELS"</p>
                    <h2>"Direct USDC route"</h2>
                    payment_route_selector(
                        action: "/payments/intents",
                        routes: routes,
                        attrs: attributes! { class="cf-payment-routes" },
                        <input type="hidden" name="csrf_token" value=(csrf)>
                    )
                </div>
                <aside>
                    order_totals(
                        lines: totals_for_quote(&quote),
                        attrs: attributes! { class="cf-order-totals" },
                        <div class="cf-address-summary">
                            <strong>"Ship to"</strong>
                            for line in address.lines() {
                                <span>(line)</span>
                            }
                            <a href="/checkout">"Change coordinates"</a>
                        </div>
                    )
                </aside>
            </section>
        </main>
    }
}

#[route(POST "/payments/intents")]
pub async fn create_payment(cx: &Cx, Form(input): Form<PaymentRouteForm>) -> Result<SeeOther> {
    verify_csrf(cx, &input.csrf_token)?;
    let address = read_address(cx)
        .ok_or_else(|| bad_request("enter a shipping address before choosing payment"))?;
    let order = store(cx)
        .create_order(cart_id(cx), address, &input.route_id)
        .await
        .map_err(store_error)?;
    Ok(see_other(&format!("/orders/{}/payment", order.public_id)))
}

#[page("/orders/{order_id}/payment")]
pub async fn order_payment(cx: &Cx) -> Result {
    let order_id = path_param::<OrderId>(cx);
    let order = store(cx).order(order_id).await.map_err(store_error)?;
    let csrf = csrf_token(cx);
    let status = BlockPaymentStatus {
        state: payment_state(order.payment.state),
        title: "Awaiting testnet transfer".to_owned(),
        message: "This is a review-safe payment intent. Connect-wallet wiring is credential-gated; use the staging simulator below to exercise verification, replay protection, and fulfillment handoff without real value.".to_owned(),
        amount: format_usdc(order.payment.amount_usdc_micros),
        network: format!(
            "{} · {}",
            order.payment.route.network, order.payment.route.environment
        ),
        recipient: Some(order.payment.recipient.clone()),
        transaction_href: None,
        transaction_label: None,
        recovery_href: Some(format!("/orders/{}", order.public_id)),
    };

    view! {
        <main class="cf-commerce">
            store_header(cart_count: 0)
            commerce_intro(
                kicker: format!("PAYMENT INTENT / {}", order.payment.public_id),
                title: "Transmit on the test channel.".to_owned(),
                copy: "Mainnet routes are disabled. The server is the authority for amount, recipient, transaction uniqueness, and final order state.".to_owned()
            )
            <section class="cf-payment-layout">
                payment_status(
                    status: status,
                    attrs: attributes! { class="cf-payment-status" }
                )
                match order.state {
                    OrderState::AwaitingPayment => <div class="cf-payment-controls">
                        <section class="cf-wallet-connect">
                            <p class="cf-kicker">"REOWN APPKIT / TESTNET ONLY"</p>
                            <h2>"Connect a wallet"</h2>
                            <p>
                                "Opens Solana Devnet, Ethereum Sepolia, and Optimism Sepolia. Connection never confirms an order; the server still verifies the route and transaction."
                            </p>
                            <button type="button" data-wallet-connect="">"Open testnet wallet"</button>
                        </section>
                        <form
                            method="post"
                            action=(format!("/orders/{}/simulate-payment", order.public_id))
                            class="cf-simulator"
                        >
                            <input type="hidden" name="csrf_token" value=(csrf)>
                            <p class="cf-kicker">"STAGING CONTROL"</p>
                            <h2>"Simulate verified USDC"</h2>
                            <p>
                                "Creates a unique test transaction marker, commits the inventory reservation, and moves the order to fulfillment review."
                            </p>
                            <button type="submit">"Confirm test transfer"</button>
                        </form>
                    </div>,
                    _ => <a class="cf-primary-link" href=(format!("/orders/{}", order.public_id))>
                        "Open order receipt"
                    </a>,
                }
            </section>
        </main>
    }
}

#[route(POST "/orders/{order_id}/simulate-payment")]
pub async fn simulate_payment(cx: &Cx, Form(input): Form<MutationForm>) -> Result<SeeOther> {
    verify_csrf(cx, &input.csrf_token)?;
    if store(cx).environment() == "production" {
        return Err(bad_request("payment simulation is disabled in production").into());
    }
    let order_id = path_param::<OrderId>(cx);
    let transaction_hash = format!("test_{}", Uuid::new_v4().simple());
    store(cx)
        .simulate_payment(order_id, &transaction_hash)
        .await
        .map_err(store_error)?;
    Ok(see_other(&format!("/orders/{order_id}")))
}

#[page("/orders/{order_id}")]
pub async fn order_page(cx: &Cx) -> Result {
    let order_id = path_param::<OrderId>(cx);
    let order = store(cx).order(order_id).await.map_err(store_error)?;
    let receipt = OrderReceipt {
        order_number: order.public_id.clone(),
        status: order.state.label().to_owned(),
        placed_at: order
            .created_at
            .format("%B %-d, %Y · %H:%M UTC")
            .to_string(),
        lines: order
            .cart
            .lines
            .iter()
            .map(|line| ReceiptLine {
                title: line.product.name.clone(),
                quantity: line.quantity,
                total: format_usd(line.line_total_cents()),
            })
            .collect(),
        total: format_usd(order.quote.total_cents),
        shipping_address: order.address.lines(),
        tracking_label: order
            .tracking_number
            .as_ref()
            .map(|number| format!("Track fixture {number}")),
        tracking_href: order.tracking_href.clone(),
        continue_href: "/shop".to_owned(),
    };

    view! {
        <main class="cf-commerce">
            store_header(cart_count: 0)
            commerce_intro(
                kicker: "ORDER SIGNAL".to_owned(),
                title: "The transmission was received.".to_owned(),
                copy: "The receipt is immutable host data rendered through the shared Topcoat block. Fulfillment remains operator-approved.".to_owned()
            )
            <section class="cf-receipt-layout">
                order_receipt(
                    receipt: receipt,
                    attrs: attributes! { class="cf-order-receipt" }
                )
                match order.state {
                    OrderState::AwaitingPayment => <a
                        class="cf-primary-link"
                        href=(format!("/orders/{}/payment", order.public_id))
                    >
                        "Resume test payment"
                    </a>,
                    _ => {},
                }
            </section>
        </main>
    }
}

#[page("/ops/orders")]
pub async fn operations(cx: &Cx) -> Result {
    if store(cx).environment() == "production" {
        return Err(not_found().into());
    }
    let orders = store(cx).orders().await.map_err(store_error)?;
    let csrf = csrf_token(cx);

    view! {
        <main class="cf-commerce cf-ops">
            store_header(cart_count: 0)
            commerce_intro(
                kicker: "OPS / STAGING CONSOLE".to_owned(),
                title: "Approve the handoff.".to_owned(),
                copy: "This simulator is non-production by construction. Every label is a USPS test-environment fixture and requires an explicit operator action.".to_owned()
            )
            <section class="cf-ops-table" aria-labelledby="ops-title">
                <div class="cf-section-heading">
                    <p class="cf-kicker">"FULFILLMENT QUEUE"</p>
                    <h2 id="ops-title">"Orders awaiting action"</h2>
                </div>
                match orders.is_empty() {
                    true => <p class="cf-empty-row">"No orders have entered the queue."</p>,
                    false => <div class="cf-order-list">
                        for order in orders {
                            <article class="cf-order-row">
                                <div>
                                    <span>(order.public_id.as_str())</span>
                                    <strong>(order.state.label())</strong>
                                </div>
                                <dl>
                                    <div><dt>"Value"</dt><dd>(format_usd(order.quote.total_cents))</dd></div>
                                    <div><dt>"Route"</dt><dd>(order.payment.route.network.as_str())</dd></div>
                                    <div><dt>"Recipient"</dt><dd>(order.address.name.as_str())</dd></div>
                                </dl>
                                <div class="cf-ops-actions">
                                    <a href=(format!("/orders/{}", order.public_id))>"Inspect"</a>
                                    match order.state {
                                        OrderState::FulfillmentReview => <form
                                            method="post"
                                            action=(format!("/ops/orders/{}/approve-label", order.public_id))
                                        >
                                            <input type="hidden" name="csrf_token" value=(csrf.as_str())>
                                            <button type="submit">"Approve fixture label"</button>
                                        </form>,
                                        _ => {},
                                    }
                                </div>
                            </article>
                        }
                    </div>,
                }
            </section>
        </main>
    }
}

#[route(POST "/ops/orders/{order_id}/approve-label")]
pub async fn approve_label(cx: &Cx, Form(input): Form<MutationForm>) -> Result<SeeOther> {
    verify_csrf(cx, &input.csrf_token)?;
    if store(cx).environment() == "production" {
        return Err(not_found().into());
    }
    let order_id = path_param::<OrderId>(cx);
    store(cx)
        .approve_label(order_id)
        .await
        .map_err(store_error)?;
    Ok(see_other("/ops/orders"))
}
