//! Stamps the build with the short commit QA reads off the `shell:first_frame` line, so a
//! deployed binary says which commit it came from instead of being guessed at with `strings`
//! (`WIRE §6`). Falls back to `unknown` outside a git checkout.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=HES_COMMIT");
    // Re-stamp whenever the checkout moves: without this the commit went stale after a rebase
    // (the binary kept reporting the commit it was first built at).
    if let Some(head) = git_head_path() {
        println!("cargo:rerun-if-changed={head}");
    }
    let commit = std::env::var("HES_COMMIT")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .or_else(git_commit)
        .unwrap_or_else(|| "unknown".to_string());
    println!("cargo:rustc-env=HES_COMMIT={commit}");
}

fn git_head_path() -> Option<String> {
    let output = std::process::Command::new("git")
        .args(["rev-parse", "--git-path", "HEAD"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let path = String::from_utf8(output.stdout).ok()?.trim().to_string();
    (!path.is_empty()).then_some(path)
}

fn git_commit() -> Option<String> {
    let output = std::process::Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let sha = String::from_utf8(output.stdout).ok()?.trim().to_string();
    (!sha.is_empty()).then_some(sha)
}
