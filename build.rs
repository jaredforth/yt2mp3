// Fetches the pinned yt-dlp and ffmpeg binaries into vendor/ (checksum-verified) so lib.rs can embed them.
// ponytail: macOS arm64 only; add other targets by adding URL+sha pairs here.
use std::{fs, path::Path, process::Command};

const YTDLP_URL: &str = "https://github.com/yt-dlp/yt-dlp/releases/download/2026.11.23/yt-dlp_macos";
const YTDLP_SHA: &str = "57654854886d0398a798895aadf5173e2749fbb5e249b9f3728022ab376e11fb"; // official SHA2-256SUMS
const FFMPEG_URL: &str = "https://github.com/eugeneware/ffmpeg-static/releases/download/b6.1.1/ffmpeg-darwin-arm64";
const FFMPEG_SHA: &str = "a90e3db6a3fd35f6074b013f948b1aa45b31c6375489d39e572bea3f18336584"; // GitHub release asset digest

fn sh(cmd: &str) {
    assert!(Command::new("sh").args(["-c", cmd]).status().unwrap().success(), "failed: {cmd}");
}

fn sha(p: &Path) -> String {
    let out = Command::new("shasum").args(["-a", "256"]).arg(p).output().unwrap();
    String::from_utf8(out.stdout).unwrap().split_whitespace().next().unwrap_or("").to_string()
}

fn ensure(name: &str, fetch: &str, want: &str) {
    let p = Path::new("vendor").join(name);
    if p.exists() && sha(&p) == want {
        return;
    }
    sh(fetch);
    let got = sha(&p);
    assert_eq!(got, want, "checksum mismatch for vendor/{name}; refusing to embed");
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let (os, arch) = (std::env::var("CARGO_CFG_TARGET_OS").unwrap(), std::env::var("CARGO_CFG_TARGET_ARCH").unwrap());
    assert!(os == "macos" && arch == "aarch64", "yt2mp3 embeds tools for macOS arm64 only (got {os}/{arch})");
    fs::create_dir_all("vendor").unwrap();
    ensure("yt-dlp", &format!("curl -fsSL -o vendor/yt-dlp {YTDLP_URL}"), YTDLP_SHA);
    ensure("ffmpeg", &format!("curl -fsSL -o vendor/ffmpeg {FFMPEG_URL}"), FFMPEG_SHA);
}
