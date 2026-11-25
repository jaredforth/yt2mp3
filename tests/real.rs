// Integration tests: run the real binary. The mp3 test hits YouTube and needs yt-dlp + ffmpeg on PATH.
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
fn downloads_real_video_as_mp3() {
    let dir = std::env::temp_dir().join(format!("yt2mp3-it-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    // "Me at the zoo": the first YouTube video, 19s, stable.
    let status = bin().arg("https://www.youtube.com/watch?v=jNQXAC9IVRw").current_dir(&dir).status().unwrap();
    assert!(status.success());
    let mp3 = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).find(|p| p.extension().is_some_and(|e| e == "mp3")).expect("no mp3 written");
    let bytes = std::fs::read(&mp3).unwrap();
    assert!(bytes.len() > 50_000, "mp3 too small: {}", bytes.len());
    assert!(bytes.starts_with(b"ID3") || bytes[0] == 0xFF, "not an mp3");
    std::fs::remove_dir_all(&dir).unwrap();
}
