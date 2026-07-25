use std::{
    env,
    error::Error,
    fs, io,
    path::{Path, PathBuf},
};

use coldfront_ui::organisms::landing_shell;
use topcoat::{context::Cx, view::view};

const STYLES: &str = include_str!("../../../crates/coldfront-ui/src/coldfront.css");
const AUTH_SCRIPT: &str = include_str!("../../../crates/coldfront-ui/src/auth.js");

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let output_dir = env::args_os()
        .nth(1)
        .map_or_else(|| PathBuf::from("dist"), PathBuf::from);
    let clerk_publishable_key = env::var("CLERK_PUBLISHABLE_KEY").unwrap_or_default();

    export(&output_dir, &clerk_publishable_key).await?;
    println!("Exported Cold Front to {}", output_dir.display());

    Ok(())
}

async fn export(output_dir: &Path, clerk_publishable_key: &str) -> Result<(), Box<dyn Error>> {
    let assets_dir = output_dir.join("assets");
    fs::create_dir_all(&assets_dir)?;

    let html = render_page(clerk_publishable_key)
        .await
        .map_err(|error| io::Error::other(error.to_string()))?;
    fs::write(output_dir.join("index.html"), &html)?;
    fs::write(output_dir.join("404.html"), html)?;
    fs::write(output_dir.join(".nojekyll"), "")?;
    fs::write(assets_dir.join("coldfront.css"), STYLES)?;
    fs::write(assets_dir.join("auth.js"), AUTH_SCRIPT)?;

    Ok(())
}

async fn render_page(clerk_publishable_key: &str) -> topcoat::Result<String> {
    let cx = &Cx::default();
    let page = view! { cx =>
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
                <link rel="stylesheet" href="assets/coldfront.css">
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
                landing_shell()
                <script type="module" src="assets/auth.js"></script>
            </body>
        </html>
    }?;

    Ok(page.render(cx))
}

#[cfg(test)]
mod tests {
    use super::render_page;

    #[tokio::test]
    async fn renders_a_pages_safe_document() {
        let html = render_page("").await.unwrap();

        assert!(html.starts_with("<!DOCTYPE html>"));
        assert!(html.contains(r#"href="assets/coldfront.css""#));
        assert!(html.contains(r#"src="assets/auth.js""#));
        assert!(html.contains(r#"href="./""#));
        assert!(html.contains("Your cover is blown."));
        assert!(!html.contains("_topcoat"));
        assert!(!html.to_ascii_lowercase().contains("dog"));
        assert!(!html.to_ascii_lowercase().contains("ledger"));
    }
}
