fn main() {
    let argv: Vec<String> = std::env::args().collect();
    std::process::exit(yt2mp3::run(&argv, "yt-dlp"));
}
