use std::env;
use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode};

struct WasmApp {
    crate_dir: &'static str,
    route: &'static str,
    title: &'static str,
    description: &'static str,
    js_file: &'static str,
}

const WASM_APPS: &[WasmApp] = &[
    WasmApp {
        crate_dir: "apps/toml-bot-synthesizer",
        route: "synthesizer",
        title: "Synthesizer",
        description: "WebAudio + WebGPU Synthesizer",
        js_file: "toml_bot_synthesizer.js",
    },
];

const APP_HTML_TEMPLATE: &str = include_str!("../templates/app.html");
const INDEX_HTML_TEMPLATE: &str = include_str!("../templates/index.html");
const DEFAULT_DESKTOP_APP: &str = "desktop-sequencer";

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let task = args.next();

    match task.as_deref() {
        Some("build") => {
            if !build_all_wasm() {
                return ExitCode::FAILURE;
            }
        }
        Some("dev") => {
            if !build_all_wasm() || !dev_cloudflare() {
                return ExitCode::FAILURE;
            }
        }
        Some("deploy") => {
            if !build_all_wasm() || !deploy_cloudflare() {
                return ExitCode::FAILURE;
            }
        }
        Some("desktop") => {
            let app = args.next();
            if !run_desktop(app.as_deref().unwrap_or(DEFAULT_DESKTOP_APP)) {
                return ExitCode::FAILURE;
            }
        }
        _ => {
            eprintln!("Usage: cargo xtask <build|dev|deploy|desktop [app]>");
            return ExitCode::FAILURE;
        }
    }

    ExitCode::SUCCESS
}

fn run_desktop(package: &str) -> bool {
    println!("==> Running desktop app: {package}...");
    Command::new("cargo")
        .args(["run", "--release", "-p", package])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn build_all_wasm() -> bool {
    let root = env::current_dir().expect("Failed to read current directory");
    let public_dir = root.join("apps/toml-bot/public");

    // Clean up old sim route directory if it still exists
    let stale_sim = public_dir.join("sim");
    if stale_sim.exists() {
        let _ = fs::remove_dir_all(&stale_sim);
    }

    for app in WASM_APPS {
        let app_dir = public_dir.join(app.route);
        let pkg_dir = app_dir.join("pkg");

        if pkg_dir.exists() {
            let _ = fs::remove_dir_all(&pkg_dir);
        }

        println!("==> Building Wasm: {} -> {}...", app.crate_dir, pkg_dir.display());
        let ok = Command::new("wasm-pack")
                .args(["build", "--target", "web", "--out-dir"])
                .arg(&pkg_dir)
                .current_dir(root.join(app.crate_dir))
                .status()
                .map(|s| s.success())
                .unwrap_or(false);

        if !ok {
            eprintln!("Failed to build {}", app.crate_dir);
            return false;
        }

        let pkg_gitignore = Path::new(&pkg_dir).join(".gitignore");
        if pkg_gitignore.exists() {
            let _ = fs::remove_file(pkg_gitignore);
        }

        let mut nav_items = vec![r#"    <a href="/">Home</a>"#.to_string()];
        for nav_app in WASM_APPS {
            let current = if nav_app.route == app.route {
                r#" aria-current="page""#
            } else {
                ""
            };
            nav_items.push(format!(
                r#"    <a href="/{}/"{}>{}</a>"#,
                nav_app.route, current, nav_app.title
            ));
        }
        let nav_html = nav_items.join("\n");

        let js_path = format!("/{}/pkg/{}", app.route, app.js_file);
        let html = APP_HTML_TEMPLATE
            .replace("{{TITLE}}", app.title)
            .replace("{{NAV_LINKS}}", &nav_html)
            .replace("{{JS_PATH}}", &js_path);

        if let Err(e) = fs::write(app_dir.join("index.html"), html) {
            eprintln!("Failed to write index.html for {}: {e}", app.route);
            return false;
        }
    }

    generate_root_index(&public_dir)
}


fn dev_cloudflare() -> bool {
    println!("==> Starting local preview server...");
    Command::new("npx")
        .args(["wrangler@latest", "dev"])
        .current_dir("apps/toml-bot")
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn deploy_cloudflare() -> bool {
    println!("==> Deploying to Cloudflare...");
    Command::new("npx")
        .args(["wrangler@latest", "deploy"])
        .current_dir("apps/toml-bot")
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn generate_root_index(public_dir: &Path) -> bool {
    let links: String = WASM_APPS
        .iter()
        .map(|app| {
            format!(
                r#"      <a class="app-card" href="/{}/">
        <strong>{}</strong>
        <span>{}</span>
      </a>"#,
                app.route, app.title, app.description
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    let html = INDEX_HTML_TEMPLATE.replace("{{APP_LINKS}}", &links);
    if let Err(e) = fs::write(public_dir.join("index.html"), html) {
        eprintln!("Failed to write root index.html: {e}");
        return false;
    }
    true
}
