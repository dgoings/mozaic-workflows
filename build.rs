use std::path::{Path, PathBuf};

use anyhow::Context;

const CLIENTS: [Client; 3] = [
    Client {
        package: "deckard:schedules",
        link: "https://github.com/dgoings/mozaic-schedules",
    },
    Client {
        package: "deckard:todo",
        link: "https://github.com/dgoings/mozaic-todo",
    },
    Client {
        package: "deckard:workbook-board",
        link: "https://github.com/dgoings/mozaic-workbook-board",
    },
];

struct Client {
    package: &'static str,
    link: &'static str,
}

fn main() -> anyhow::Result<()> {
    mozaic_witgen::repo_build_script("../..", "wit/workflows.wit")?;
    let dirs = wit_dirs()?;
    CLIENTS
        .iter()
        .try_for_each(|client| generated(client, &dirs))
}

fn wit_dirs() -> anyhow::Result<Vec<PathBuf>> {
    let mut dirs = match std::env::var_os("MOZAIC_EXTENSIONS") {
        Some(yours) => mozaic_witgen::extension_wit_dirs(Path::new(&yours))?,
        None => Vec::new(),
    };
    let sdk = std::env::var_os("MOZAIC_SDK").context("MOZAIC_SDK isn't set")?;
    dirs.extend(mozaic_witgen::repo_wit_dirs(Path::new(&sdk))?);
    Ok(dirs)
}

fn generated(client: &Client, dirs: &[PathBuf]) -> anyhow::Result<()> {
    let wit = installed(client.package, dirs)?.with_context(|| {
        format!(
            "{} isn't one of your extensions. Add it first: mozaic ext add {}",
            client.package, client.link
        )
    })?;
    let beside: Vec<&Path> = dirs.iter().map(PathBuf::as_path).collect();
    let rust = mozaic_witgen::generate_beside(&wit, &beside)?.rust;
    let out = PathBuf::from(std::env::var("OUT_DIR").context("OUT_DIR isn't set")?);
    let module = client.package.replace([':', '-'], "_");
    std::fs::write(out.join(format!("{module}.rs")), rust)?;
    println!("cargo::rerun-if-changed={}", wit.display());
    Ok(())
}

fn installed(package: &str, dirs: &[PathBuf]) -> anyhow::Result<Option<PathBuf>> {
    let line = format!("package {package}@");
    for dir in dirs.iter().filter(|dir| !dir.ends_with("history")) {
        for entry in std::fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
            let path = entry?.path();
            if path.extension().is_some_and(|extension| extension == "wit")
                && std::fs::read_to_string(&path)?
                    .lines()
                    .any(|text| text.starts_with(&line))
            {
                return Ok(Some(path));
            }
        }
    }
    Ok(None)
}
