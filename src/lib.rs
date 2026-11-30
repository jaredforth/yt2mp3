use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::fs;

use mp3lame_encoder::{Builder, DualPcm, FlushNoGap, MonoPcm, Quality, VbrMode};
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::formats::{probe::Hint, FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

// Pinned for reproducibility. When YouTube breaks it, bump both (checksum from the release's SHA2-256SUMS).
const YTDLP_URL: &str = "https://github.com/yt-dlp/yt-dlp/releases/download/2026.11.23/yt-dlp_macos";
const YTDLP_SHA: &str = "57654854886d0398a798895aadf5173e2749fbb5e249b9f3728022ab376e11fb";

/// yt-dlp downloads the AAC (m4a) stream untouched and prints its final path; we transcode it ourselves.
/// Playlists land in a `<playlist title>/` dir, tracks prefixed `<n>-`; `-i` keeps going past unavailable videos.
fn args(url: &str) -> Vec<String> {
    ["-f", "bestaudio[ext=m4a]", "-i", "-q", "--no-warnings", "--no-simulate", "--print", "after_move:filepath", "-o", "%(playlist_title|.)s/%(playlist_index&{}-|)s%(title)s.%(ext)s", url]
        .map(String::from)
        .to_vec()
}

/// Download `url` to dir/name-<sha8> (once), verified against `sha`; the file only appears after the check passes.
/// ponytail: shells out to curl/shasum (ship with macOS) instead of an HTTP+hash crate; swap if we leave macOS.
pub fn fetch(dir: &Path, url: &str, sha: &str) -> Result<PathBuf, String> {
    let p = dir.join(format!("yt-dlp-{}", &sha[..8]));
    if p.exists() {
        return Ok(p);
    }
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let tmp = p.with_extension(format!("part{}", std::process::id())); // per-process: concurrent first runs must not clobber each other
    eprintln!("downloading yt-dlp (first run)...");
    let ok = Command::new("curl").args(["-fsSL", "-o"]).arg(&tmp).arg(url).status().map_err(|e| format!("curl: {e}"))?.success();
    let got = Command::new("shasum").args(["-a", "256"]).arg(&tmp).output().ok().and_then(|o| String::from_utf8(o.stdout).ok()).and_then(|o| o.split_whitespace().next().map(String::from));
    if !ok || got.as_deref() != Some(sha) {
        let _ = fs::remove_file(&tmp);
        return Err(if ok { "yt-dlp checksum mismatch; refusing to run it".into() } else { format!("download failed: {url}") });
    }
    fs::set_permissions(&tmp, fs::Permissions::from_mode(0o755)).and_then(|_| fs::rename(&tmp, &p)).map_err(|e| e.to_string())?;
    Ok(p)
}

pub fn cache_dir(home: Option<OsString>) -> PathBuf {
    home.map_or_else(std::env::temp_dir, PathBuf::from).join("Library/Caches/yt2mp3")
}

/// Decode an m4a/AAC file and write it as VBR V0 mp3 to `out`.
pub fn transcode(src: &Path, out: &Path) -> Result<(), String> {
    let e = |x: &dyn std::fmt::Display| x.to_string();
    let mss = MediaSourceStream::new(Box::new(fs::File::open(src).map_err(|x| e(&x))?), Default::default());
    let mut fmt = symphonia::default::get_probe().probe(&Hint::new(), mss, FormatOptions::default(), MetadataOptions::default()).map_err(|x| e(&x))?;
    let track = fmt.default_track(TrackType::Audio).ok_or("no audio track")?;
    let id = track.id;
    let params = track.codec_params.as_ref().and_then(|p| p.audio()).ok_or("no audio params")?;
    let mut dec = symphonia::default::get_codecs().make_audio_decoder(params, &AudioDecoderOptions::default()).map_err(|x| e(&x))?;

    let mut enc: Option<mp3lame_encoder::Encoder> = None;
    let mut mp3 = Vec::new();
    let (mut pcm, mut l, mut r) = (Vec::<f32>::new(), Vec::<f32>::new(), Vec::<f32>::new());
    while let Some(pkt) = fmt.next_packet().map_err(|x| e(&x))? {
        if pkt.track_id != id {
            continue;
        }
        let Ok(buf) = dec.decode(&pkt) else { continue }; // skip corrupt packets
        let (n, ch) = (buf.frames(), buf.spec().channels().count().max(1));
        if enc.is_none() {
            let mut b = Builder::new().ok_or("lame init")?;
            b.set_sample_rate(buf.spec().rate()).map_err(|x| e(&x))?;
            b.set_num_channels(ch.min(2) as u8).map_err(|x| e(&x))?;
            b.set_vbr_mode(VbrMode::Mtrh).map_err(|x| e(&x))?;
            b.set_vbr_quality(Quality::Best).map_err(|x| e(&x))?;
            enc = Some(b.build().map_err(|x| e(&x))?);
        }
        pcm.resize(n * ch, 0.0);
        buf.copy_to_slice_interleaved(&mut pcm);
        l.clear();
        r.clear();
        for f in pcm.chunks(ch) {
            l.push(f[0]);
            r.push(f[ch.min(2) - 1]); // ponytail: >2 channels keeps only first and last; downmix if it matters
        }
        let en = enc.as_mut().unwrap();
        mp3.reserve(mp3lame_encoder::max_required_buffer_size(n));
        if ch == 1 { en.encode_to_vec(MonoPcm(&l), &mut mp3) } else { en.encode_to_vec(DualPcm { left: &l, right: &r }, &mut mp3) }.map_err(|x| e(&x))?;
    }
    let mut en = enc.ok_or("no audio decoded")?;
    mp3.reserve(7200);
    en.flush_to_vec::<FlushNoGap>(&mut mp3).map_err(|x| e(&x))?;
    fs::write(out, mp3).map_err(|x| e(&x))
}

/// Run `program` (yt-dlp) on argv[1], transcode what it downloaded to mp3; returns the exit code.
pub fn run(argv: &[String], program: &Path) -> i32 {
    let Some(url) = argv.get(1) else {
        eprintln!("usage: yt2mp3 <youtube-url>");
        return 2;
    };
    let out = match Command::new(program).args(args(url)).stderr(Stdio::inherit()).output() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("failed to run {} ({e})", program.display());
            return 1;
        }
    };
    let stdout = String::from_utf8_lossy(&out.stdout);
    let files: Vec<PathBuf> = stdout.lines().filter(|l| !l.is_empty()).map(PathBuf::from).collect();
    let mut code = if out.status.success() { 0 } else { out.status.code().unwrap_or(1) };
    if files.is_empty() && code == 0 {
        eprintln!("yt-dlp reported no output file");
        return 1;
    }
    for src in files {
        match transcode(&src, &src.with_extension("mp3")) {
            Ok(()) => {
                let _ = fs::remove_file(&src);
            }
            Err(e) => {
                eprintln!("transcode failed for {}: {e}", src.display());
                code = 1;
            }
        }
    }
    code
}

/// Fetch yt-dlp into the cache dir if missing, then run.
pub fn run_embedded(argv: &[String], home: Option<OsString>) -> i32 {
    if argv.len() < 2 {
        return run(argv, Path::new("")); // usage error, no download needed
    }
    let dir = cache_dir(home);
    match fetch(&dir, YTDLP_URL, YTDLP_SHA) {
        Ok(ytdlp) => run(argv, &ytdlp),
        Err(e) => {
            eprintln!("cannot get yt-dlp into {}: {e}", dir.display());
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
        let a = args("u");
        assert_eq!(a.last().unwrap(), "u");
        assert!(a.windows(2).any(|w| w == ["--print", "after_move:filepath"]));
    }

    #[test]
    fn missing_url_is_usage_error() {
        assert_eq!(run(&argv(&["yt2mp3"]), Path::new("true")), 2);
    }

    #[test]
    fn passes_through_exit_codes() {
        let a = argv(&["yt2mp3", "u"]);
        assert_eq!(run(&a, Path::new("true")), 1)  /* true prints nothing */;
        assert_eq!(run(&a, Path::new("false")), 1);
    }

    #[test]
    fn missing_program_fails() {
        assert_eq!(run(&argv(&["yt2mp3", "u"]), Path::new("no-such-program-xyz")), 1);
    }

    const ABC_SHA: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    #[test]
    fn fetch_verifies_installs_and_reuses() {
        let d = tmp("fetch");
        let src = tmp("fetch-src");
        fs::create_dir_all(&src).unwrap();
        fs::write(src.join("f"), b"abc").unwrap();
        let url = format!("file://{}", src.join("f").display());
        let p = fetch(&d, &url, ABC_SHA).unwrap();
        assert_eq!(fs::read(&p).unwrap(), b"abc");
        assert_eq!(fs::metadata(&p).unwrap().permissions().mode() & 0o777, 0o755);
        fs::remove_file(src.join("f")).unwrap(); // source gone: must reuse the cached file
        assert_eq!(fetch(&d, &url, ABC_SHA).unwrap(), p);
        fs::remove_dir_all(&d).unwrap();
        fs::remove_dir_all(&src).unwrap();
    }

    #[test]
    fn fetch_rejects_bad_checksum_and_failed_download() {
        let d = tmp("fetchbad");
        let src = tmp("fetchbad-src");
        fs::create_dir_all(&src).unwrap();
        fs::write(src.join("f"), b"tampered").unwrap();
        let url = format!("file://{}", src.join("f").display());
        assert!(fetch(&d, &url, ABC_SHA).unwrap_err().contains("checksum"));
        assert_eq!(fs::read_dir(&d).unwrap().count(), 0, "bad download must not be left behind");
        assert!(fetch(&d, "file:///no/such/file", ABC_SHA).unwrap_err().contains("download failed"));
        fs::remove_dir_all(&d).unwrap();
        fs::remove_dir_all(&src).unwrap();
    }

    #[test]
    fn fetch_fails_when_dir_unwritable() {
        assert!(fetch(Path::new("/dev/null/x"), "file:///x", ABC_SHA).is_err());
    }

    #[test]
    fn cache_dir_uses_home_or_temp() {
        assert_eq!(cache_dir(Some("/h".into())), Path::new("/h/Library/Caches/yt2mp3"));
        assert!(cache_dir(None).starts_with(std::env::temp_dir()));
    }

    #[test]
    fn run_embedded_unpack_error_and_usage() {
        assert_eq!(run_embedded(&argv(&["yt2mp3", "u"]), Some("/dev/null".into())), 1);
    }
}
