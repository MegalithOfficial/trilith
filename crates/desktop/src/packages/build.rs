use anyhow::{Context, Result, bail};
use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const FAST: [&str; 8] = [
    "--profile=trilith-dev",
    "--config=profile.trilith-dev.inherits=\"dev\"",
    "--config=profile.trilith-dev.debug=false",
    "--config=profile.trilith-dev.strip=true",
    "--config=profile.trilith-dev.panic=\"abort\"",
    "--config=profile.trilith-dev.opt-level=1",
    "--config=profile.trilith-dev.package.\"*\".opt-level=2",
    "--color=never",
];

const SMALL: [&str; 4] = [
    "--release",
    "--config=profile.release.opt-level=\"s\"",
    "--config=profile.release.lto=true",
    "--config=profile.release.strip=true",
];

fn cargo(folder: &Path, arguments: &[&str], errors: Stdio) -> Result<PathBuf> {
    let built = Command::new("cargo")
        .args([
            "build",
            "--target=wasm32-wasip3",
            "--message-format=json-render-diagnostics",
        ])
        .args(arguments)
        .current_dir(folder)
        .stderr(errors)
        .output()
        .context("couldn't run cargo; is Rust installed?")?;
    if !built.status.success() {
        bail!("{}", problems(&String::from_utf8_lossy(&built.stderr)));
    }
    let text = String::from_utf8_lossy(&built.stdout);
    let made = text
        .split('"')
        .rfind(|text| text.ends_with(".wasm") && !text.contains("/deps/"))
        .context("cargo made no .wasm file; Cargo.toml needs crate-type = [\"cdylib\"]")?;
    Ok(made.into())
}

fn problems(output: &str) -> String {
    let progress = [
        "Compiling",
        "Finished",
        "Blocking",
        "Locking",
        "Updating",
        "Adding",
    ];
    let lines: Vec<_> = output
        .lines()
        .filter(|line| {
            !progress
                .iter()
                .any(|word| line.trim_start().starts_with(word))
        })
        .collect();
    match lines.join("\n").trim() {
        "" => "the build failed".into(),
        text => text.into(),
    }
}

pub fn release(folder: &Path, wasm: &Path) -> Result<()> {
    let made = cargo(folder, &SMALL, Stdio::inherit())
        .with_context(|| format!("{} didn't build", folder.display()))?;
    std::fs::create_dir_all(wasm.parent().expect("it goes in a folder"))?;
    std::fs::copy(made, wasm)?;
    Ok(())
}

pub fn fast(folder: &Path) -> Result<(PathBuf, Vec<PathBuf>)> {
    let wasm = cargo(folder, &FAST, Stdio::piped())?;
    /* The makefile rule cargo writes next to the result, as in `made: file
    file`. */
    let rule = std::fs::read_to_string(wasm.with_extension("d")).unwrap_or_default();
    Ok((wasm, files(&rule)))
}

fn files(rule: &str) -> Vec<PathBuf> {
    let Some((_, files)) = rule.lines().next().and_then(|line| line.split_once(": ")) else {
        return Vec::new();
    };
    files
        .replace("\\ ", "\0")
        .split(' ')
        .filter(|name| !name.is_empty())
        .map(|name| name.replace('\0', " ").into())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rule_with_spaces_in_names() {
        let rule = "/t/a.wasm: /my\\ code/lib.rs /b.rs\n\n/b.rs:\n";
        assert_eq!(
            files(rule),
            [PathBuf::from("/my code/lib.rs"), "/b.rs".into()]
        );
    }
}
