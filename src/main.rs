use std::process::{exit, Command};

// ponytail: wraps yt-dlp (+ffmpeg) instead of reimplementing YouTube extraction; both must be on PATH.
fn args(url: &str) -> Vec<String> {
    ["-x", "--audio-format", "mp3", "--audio-quality", "0", "--no-playlist", "-o", "%(title)s.%(ext)s", url]
        .map(String::from)
        .to_vec()
}

fn main() {
    let Some(url) = std::env::args().nth(1) else {
        eprintln!("usage: yt2mp3 <youtube-url>");
        exit(2);
    };
    match Command::new("yt-dlp").args(args(&url)).status() {
        Ok(s) if s.success() => {}
        Ok(s) => exit(s.code().unwrap_or(1)),
        Err(e) => {
            eprintln!("failed to run yt-dlp ({e}); install: brew install yt-dlp ffmpeg");
            exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn builds_args() {
        let a = super::args("u");
        assert_eq!(a.last().unwrap(), "u");
        assert!(a.contains(&"mp3".to_string()));
    }
}
