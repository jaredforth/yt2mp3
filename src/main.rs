fn main() {
    let argv: Vec<String> = std::env::args().collect();
    std::process::exit(yt2mp3::run_embedded(&argv, std::env::var_os("HOME")));
}
