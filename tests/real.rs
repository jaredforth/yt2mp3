// Integration tests: run the real binary. The download tests hit YouTube (needs network).
use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_yt2mp3"))
}

#[test]
fn no_args_prints_usage() {
    let out = bin().output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("usage"));
}

#[test]
fn bad_url_fails() {
    let dir = std::env::temp_dir().join(format!("yt2mp3-it-{}-bad", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let status = bin().arg("https://www.youtube.com/watch?v=aaaaaaaaaaa").current_dir(&dir).status().unwrap();
    assert!(!status.success());
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Download `id` as mp3 and sanity-check it: valid header and a size consistent with `secs` of audio.
fn check(id: &str, secs: u64) {
    let dir = std::env::temp_dir().join(format!("yt2mp3-it-{}-{id}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let status = bin().arg(format!("https://www.youtube.com/watch?v={id}")).current_dir(&dir).status().unwrap();
    assert!(status.success());
    let mp3 = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).find(|p| p.extension().is_some_and(|e| e == "mp3")).expect("no mp3 written");
    let bytes = std::fs::read(&mp3).unwrap();
    // ponytail: size heuristic (>=10KB/s of audio at V0) instead of decoding; add ffprobe if it proves too loose.
    assert!(bytes.len() as u64 > secs * 10_000, "{id}: mp3 too small: {}", bytes.len());
    assert!(bytes.starts_with(b"ID3") || bytes[0] == 0xFF, "{id}: not an mp3");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn zoo() {
    check("jNQXAC9IVRw", 19); // "Me at the zoo", first YouTube video
}

// Videos from the @jaredforthmusic channel.
#[test]
fn channel_overture() {
    check("SAT9SmqlP_M", 99);
}

#[test]
fn channel_entracte() {
    check("XgtXjwrK_0Y", 77);
}

#[test]
fn channel_alone_together() {
    check("Bo7coYfJfYo", 331);
}
