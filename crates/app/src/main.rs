//! O executável do FinanceFlow.

#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--capturas") {
        let dir = args.get(i + 1).map(String::as_str).unwrap_or("capturas");
        let only: Vec<&str> = args.iter().skip(i + 2).map(String::as_str).collect();
        match financeflow_app::captures::run(std::path::Path::new(dir), &only) {
            Ok(n) => println!("{n} fotos em {dir}"),
            Err(e) => {
                eprintln!("capturas: {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    run();
}

#[cfg(windows)]
fn run() {
    financeflow_app::desktop::run();
}

#[cfg(not(windows))]
fn run() {
    eprintln!("O FinanceFlow só roda no Windows (aqui só o modo --capturas).");
}
