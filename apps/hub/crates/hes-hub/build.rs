//! Stamps the commit the hub was built from so `hub:start` can print it (WIRE §6).
//!
//! `HES_COMMIT` wins (the deploy scripts pass it, because a source tarball on a device has no
//! `.git`); otherwise the checkout's short sha; otherwise `unknown`.

use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=HES_COMMIT");
    let commit = std::env::var("HES_COMMIT")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .or_else(git_short_sha)
        .unwrap_or_else(|| "unknown".to_owned());
    println!("cargo:rustc-env=HES_COMMIT={commit}");
}

fn git_short_sha() -> Option<String> {
    let output = Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let sha = String::from_utf8(output.stdout).ok()?.trim().to_owned();
    (!sha.is_empty()).then_some(sha)
}
