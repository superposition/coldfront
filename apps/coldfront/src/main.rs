mod commerce;
mod domain;
mod store;

use coldfront_ui::{
    AUTH_SCRIPT, COMPONENT_STYLES, STYLES, WALLET_SCRIPT, organisms::landing_shell,
};
use topcoat::{
    Result,
    asset::{AssetBundle, RouterBuilderAssetExt},
    context::{Cx, app_context},
    cookie::{Key, RouterBuilderCookieExt},
    router::{Router, RouterBuilderDiscoverExt, Slot, layout, page, route},
    view::view,
};

use store::CommerceStore;

#[tokio::main]
async fn main() {
    let store = CommerceStore::connect()
        .await
        .expect("commerce store should initialize");
    let cookie_key = cookie_key(store.environment());

    let router = Router::builder()
        .discover()
        .assets(AssetBundle::load().unwrap())
        .app_context(store)
        .app_context(cookie_key)
        .cookies()
        .build();

    topcoat::start(router).await.unwrap();
}

fn cookie_key(environment: &str) -> Key {
    match std::env::var("COOKIE_KEY")
        .ok()
        .filter(|value| value.len() >= 32)
    {
        Some(secret) => Key::derive_from(secret.as_bytes()),
        None if environment == "production" => {
            panic!("COOKIE_KEY with at least 32 characters is required in production")
        }
        None => Key::derive_from(b"coldfront-local-cookie-key-change-before-deploy"),
    }
}

#[layout("/")]
async fn root_layout(slot: Slot<'_>) -> Result {
    let clerk_publishable_key = std::env::var("CLERK_PUBLISHABLE_KEY").unwrap_or_default();
    let reown_project_id = std::env::var("REOWN_PROJECT_ID").unwrap_or_default();

    view! {
        <!DOCTYPE html>
        <html lang="en" class="dark">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <meta
                    name="description"
                    content="Cold Front — a fictional Arctic espionage game about a burned agent, a compromised channel, and one impossible extraction."
                >
                <title>"Cold Front — Your cover is blown"</title>
                <meta
                    name="clerk-publishable-key"
                    content=(clerk_publishable_key)
                >
                <meta
                    name="reown-project-id"
                    content=(reown_project_id)
                >
                topcoat::dev::script()
                <link rel="stylesheet" href=(COMPONENT_STYLES)>
                <link rel="stylesheet" href=(STYLES)>
            </head>
            <body class="cf-site">
                <div
                    class="cf-auth-dock"
                    data-clerk-auth=""
                    data-state="loading"
                    aria-live="polite"
                >
                    <button type="button" disabled="">"Opening secure channel…"</button>
                </div>
                (slot.await?)
                <script type="module" src=(AUTH_SCRIPT)></script>
                <script type="module" src=(WALLET_SCRIPT)></script>
            </body>
        </html>
    }
}

#[page("/")]
async fn home() -> Result {
    view! { landing_shell() }
}

#[route(GET "/health")]
async fn health(cx: &Cx) -> Result<&'static str> {
    app_context::<CommerceStore>(cx)
        .health()
        .await
        .map_err(topcoat::router::internal_server_error)?;
    Ok("coldfront:ok")
}
