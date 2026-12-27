//! Painel da Akemi: uma janela para configurar tudo dela.
//!
//!     akemi-painel                 (acha a pasta da Akemi sozinho)
//!     akemi-painel C:\Akemi        (ou diga onde ela está)
//!
//! Edita o `.env` (sem estragar os comentários), o `data/painel.json`, a
//! personalidade, os gatilhos e o `mcp.json`. Veja docs/PAINEL_RUST.md.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

fn main() -> eframe::Result<()> {
    if std::env::args().any(|a| a == "--help" || a == "-h") {
        println!("Uso: akemi-painel [pasta-da-akemi]\n\nAbre o painel para configurar a Akemi.");
        return Ok(());
    }
    let pasta = std::env::args_os().nth(1).map(std::path::PathBuf::from);
    akemi_painel::executar_painel_em(pasta)
}
