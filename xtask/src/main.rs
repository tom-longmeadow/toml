use std::env;
use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode};

/// (Wasm crate directory, output directory relative to repo root)
const WASM_APPS: &[(&str, &str)] = &[
    ("apps/toml-bot-sim", "apps/toml-bot/public/sim/pkg"),
    ("apps/toml-bot-sequencer", "apps/toml-bot/public/sequencer/pkg"),
];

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

    for (crate_dir, rel_out_dir) in WASM_APPS {
        let abs_out_dir = root.join(rel_out_dir);

        // Remove stale build artifacts so old filenames never linger
        if abs_out_dir.exists() {
            let _ = fs::remove_dir_all(&abs_out_dir);
        }

        println!("==> Building Wasm: {crate_dir} -> {}...", abs_out_dir.display());
        let ok = Command::new("wasm-pack")
            .args([
                "build",
                "--target",
                "web",
                "--out-dir",
                abs_out_dir.to_str().unwrap(),
            ])
            .current_dir(root.join(crate_dir))
            .status()
            .map(|s| s.success())
            .unwrap_or(false);

        if !ok {
            eprintln!("Failed to build {crate_dir}");
            return false;
        }

        // Remove wasm-pack's auto-generated .gitignore inside pkg/ so Wrangler uploads it!
        let pkg_gitignore = Path::new(&abs_out_dir).join(".gitignore");
        if pkg_gitignore.exists() {
            let _ = fs::remove_file(pkg_gitignore);
        }
    }
    true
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