//! The exam without the window's code: `cargo run --release --bin exam -- --exam FILE ...` (see `cli.rs`).

fn main() {
    if !humanoid::cli::run() {
        eprintln!("exam: --exam, --export, --picture, --replay, --clip, --dump or --tiny");
        std::process::exit(2);
    }
}
