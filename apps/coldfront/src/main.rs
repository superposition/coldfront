use coldfront_ui::{AUTH_SCRIPT, STYLES, organisms::landing_shell};
use topcoat::{
    Result,
    asset::{AssetBundle, RouterBuilderAssetExt},
    router::{Router, Slot, layout, page, route},
    view::view,
};

#[tokio::main]
async fn main() {
    let router = Router::builder()
        .layout(root_layout)
        .page(home)
        .route(health)
        .assets(AssetBundle::load().unwrap())
        .build();

    topcoat::start(router).await.unwrap();
}

#[layout("/")]
async fn root_layout(slot: Slot<'_>) -> Result {
    let clerk_publishable_key = std::env::var("CLERK_PUBLISHABLE_KEY").unwrap_or_default();

    view! {
        <!DOCTYPE html>
        <html lang="en">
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
                topcoat::dev::script()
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
            </body>
        </html>
    }
}

#[page("/")]
async fn home() -> Result {
    view! { landing_shell() }
}

#[route(GET "/health")]
async fn health() -> Result<&'static str> {
    Ok("coldfront:ok")
}
