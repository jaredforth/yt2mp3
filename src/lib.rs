use std::process::Command;

fn args(url: &str) -> Vec<String> {
    ["-x", "--audio-format", "mp3", "--audio-quality", "0", "--no-playlist", "-o", "%(title)s.%(ext)s", url]
        .map(String::from)
        .to_vec()
}

/// Run `program` (yt-dlp) on argv[1]; returns the process exit code.
// ponytail: wraps yt-dlp (+ffmpeg) instead of reimplementing YouTube extraction; both must be on PATH.
pub fn run(argv: &[String], program: &str) -> i32 {
    let Some(url) = argv.get(1) else {
        eprintln!("usage: yt2mp3 <youtube-url>");
        return 2;
    };
    match Command::new(program).args(args(url)).status() {
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => {
            eprintln!("failed to run {program} ({e}); install: brew install yt-dlp ffmpeg");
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

    #[test]
    fn builds_args() {
        let a = args("u");
        assert_eq!(a.last().unwrap(), "u");
        assert!(a.contains(&"mp3".to_string()));
    }

    #[test]
    fn missing_url_is_usage_error() {
        assert_eq!(run(&argv(&["yt2mp3"]), "true"), 2);
    }

    #[test]
    fn passes_through_exit_codes() {
        assert_eq!(run(&argv(&["yt2mp3", "u"]), "true"), 0);
        assert_eq!(run(&argv(&["yt2mp3", "u"]), "false"), 1);
    }

    #[test]
    fn missing_program_fails() {
        assert_eq!(run(&argv(&["yt2mp3", "u"]), "no-such-program-xyz"), 1);
    }
}
