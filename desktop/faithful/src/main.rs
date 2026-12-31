#![cfg_attr(all(windows, feature = "software"), windows_subsystem = "windows")]

use std::path::{Path, PathBuf};

/// [designed: T293] The installer puts the demo and its font beside the executable.
#[cfg(windows)]
fn installed_root() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let root = exe.parent()?;
    root.join("demo/metadata.json")
        .is_file()
        .then(|| root.to_owned())
}

fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() == 3 && args[1] == "--live-campaign-worker" {
        return args[2]
            .parse()
            .map_err(|e| format!("invalid live job identity: {e}"))
            .and_then(onenil_desktop::live_worker::run);
    }
    if args.len() == 4 && args[1] == "--campaign-worker" {
        return args[3]
            .parse()
            .map_err(|error| format!("invalid job identity: {error}"))
            .and_then(onenil_desktop::worker::run_campaign);
    }
    if args.len() == 4 && args[1] == "--worker" {
        return args[3]
            .parse()
            .map_err(|e| format!("invalid job identity: {e}"))
            .and_then(|id| onenil_desktop::worker::run(Path::new(&args[2]), id));
    }
    let argument = |name: &str| -> Result<Option<PathBuf>, String> {
        match args.iter().position(|x| x == name) {
            Some(i) => Ok(Some(PathBuf::from(
                args.get(i + 1)
                    .ok_or_else(|| format!("missing value for {name}"))?,
            ))),
            None => Ok(None),
        }
    };
    let explicit_root = argument("--root")?;
    #[cfg(windows)]
    let installed = explicit_root.is_none().then(installed_root).flatten();
    #[cfg(not(windows))]
    let installed: Option<PathBuf> = None;
    let root = explicit_root
        .or_else(|| installed.clone())
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .parent()
                .unwrap()
                .to_owned()
        });
    let font = argument("--font")?.unwrap_or_else(|| match &installed {
        Some(root) => root.join("share/PxPlus_IBM_VGA_8x16.ttf"),
        None => root.join(".cache/T51-font/PxPlus_IBM_VGA_8x16.ttf"),
    });
    let save = match (argument("--save")?, installed) {
        (Some(path), _) => path,
        (None, Some(_)) => PathBuf::from(
            std::env::var_os("LOCALAPPDATA").ok_or("Windows did not provide LOCALAPPDATA.")?,
        )
        .join("One-Nil/SAVE1.json"),
        (None, None) => root.join(".cache/desktop-campaign/SAVE1.json"),
    };
    let load = args.iter().any(|s| s == "--load");
    let choose = args.iter().any(|s| s == "--choose-save");
    let league = argument("--league")?;
    if load && choose {
        return Err("choose either --load or --choose-save".into());
    }
    #[cfg(feature = "egui")]
    if !cfg!(feature = "software") || args.iter().any(|s| s == "--egui") {
        return onenil_desktop::egui_window::run(
            root,
            font,
            save,
            load,
            choose,
            argument("--observe")?,
            league,
        );
    }
    #[cfg(feature = "software")]
    {
        onenil_desktop::software::run(
            root,
            font,
            save,
            load,
            choose,
            argument("--observe")?,
            league,
        )
    }
    #[cfg(all(feature = "egui", not(feature = "software")))]
    unreachable!();
    #[cfg(not(any(feature = "software", feature = "egui")))]
    {
        let _ = (root, font, save, load, choose, league);
        Err("Build with --features software for the native window.".into())
    }
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
