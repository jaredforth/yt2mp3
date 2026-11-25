use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{fs, io};

static YTDLP: &[u8] = include_bytes!("../vendor/yt-dlp");
static FFMPEG: &[u8] = include_bytes!("../vendor/ffmpeg");

fn args(url: &str, ffmpeg_dir: &Path) -> Vec<String> {
    let dir = ffmpeg_dir.to_string_lossy().into_owned();
    ["-x", "--audio-format", "mp3", "--audio-quality", "0", "--no-playlist", "--ffmpeg-location", &dir, "-o", "%(title)s.%(ext)s", url]
        .map(String::from)
        .to_vec()
}

/// Write `bytes` to dir/name (executable) unless an identically sized file is already there.
pub fn install(dir: &Path, name: &str, bytes: &[u8]) -> io::Result<PathBuf> {
    let p = dir.join(name);
    if fs::metadata(&p).ok().map(|m| m.len()) != Some(bytes.len() as u64) {
        fs::create_dir_all(dir)?;
        fs::write(&p, bytes).and_then(|_| fs::set_permissions(&p, fs::Permissions::from_mode(0o755)))?;
    }
    Ok(p)
}

pub fn cache_dir(home: Option<OsString>) -> PathBuf {
    home.map_or_else(std::env::temp_dir, PathBuf::from).join("Library/Caches/yt2mp3")
}

/// Run `program` (yt-dlp) on argv[1], with ffmpeg found in `ffmpeg_dir`; returns the exit code.
pub fn run(argv: &[String], program: &Path, ffmpeg_dir: &Path) -> i32 {
    let Some(url) = argv.get(1) else {
        eprintln!("usage: yt2mp3 <youtube-url>");
        return 2;
    };
    match Command::new(program).args(args(url, ffmpeg_dir)).status() {
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => {
            eprintln!("failed to run {} ({e})", program.display());
            1
        }
    }
}

/// Unpack the embedded yt-dlp and ffmpeg into the cache dir, then run.
pub fn run_embedded(argv: &[String], home: Option<OsString>) -> i32 {
    let dir = cache_dir(home);
    match (install(&dir, "ffmpeg", FFMPEG), install(&dir, "yt-dlp", YTDLP)) {
        (Ok(_), Ok(ytdlp)) => run(argv, &ytdlp, &dir),
        (a, b) => {
            eprintln!("cannot unpack embedded tools into {}: {}", dir.display(), a.err().or(b.err()).unwrap());
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("yt2mp3-ut-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn builds_args() {
        let a = args("u", Path::new("/d"));
        assert_eq!(a.last().unwrap(), "u");
        assert!(a.contains(&"mp3".to_string()));
        assert!(a.windows(2).any(|w| w == ["--ffmpeg-location", "/d"]));
    }

    #[test]
    fn missing_url_is_usage_error() {
        assert_eq!(run(&argv(&["yt2mp3"]), Path::new("true"), Path::new("/")), 2);
    }

    #[test]
    fn passes_through_exit_codes() {
        let (a, d) = (argv(&["yt2mp3", "u"]), Path::new("/"));
        assert_eq!(run(&a, Path::new("true"), d), 0);
        assert_eq!(run(&a, Path::new("false"), d), 1);
    }

    #[test]
    fn missing_program_fails() {
        assert_eq!(run(&argv(&["yt2mp3", "u"]), Path::new("no-such-program-xyz"), Path::new("/")), 1);
    }

    #[test]
    fn install_writes_executable_and_skips_when_present() {
        let d = tmp("install");
        let p = install(&d, "t", b"abc").unwrap();
        assert_eq!(fs::read(&p).unwrap(), b"abc");
        assert_eq!(fs::metadata(&p).unwrap().permissions().mode() & 0o777, 0o755);
        fs::write(&p, b"xyz").unwrap(); // same length: must not be rewritten
        install(&d, "t", b"abc").unwrap();
        assert_eq!(fs::read(&p).unwrap(), b"xyz");
        install(&d, "t", b"longer").unwrap(); // different length: rewritten
        assert_eq!(fs::read(&p).unwrap(), b"longer");
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn install_fails_when_dir_unwritable() {
        assert!(install(Path::new("/dev/null/x"), "t", b"a").is_err());
    }

    #[test]
    fn install_fails_when_target_is_a_directory() {
        let d = tmp("dirtarget");
        fs::create_dir_all(d.join("t")).unwrap();
        assert!(install(&d, "t", b"a-different-length").is_err());
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn cache_dir_uses_home_or_temp() {
        assert_eq!(cache_dir(Some("/h".into())), Path::new("/h/Library/Caches/yt2mp3"));
        assert!(cache_dir(None).starts_with(std::env::temp_dir()));
    }

    #[test]
    fn run_embedded_unpack_error_and_usage() {
        assert_eq!(run_embedded(&argv(&["yt2mp3", "u"]), Some("/dev/null".into())), 1);
        let h = tmp("home");
        assert_eq!(run_embedded(&argv(&["yt2mp3"]), Some(h.clone().into())), 2);
        fs::remove_dir_all(&h).unwrap();
    }
}
