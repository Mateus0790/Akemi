//! Executável único da Akemi.
//!
//!     akemi
//!     akemi painel
//!     akemi versao
//!     akemi status
//!     akemi atualizar --checar

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(akemi::executar(&args));
}
