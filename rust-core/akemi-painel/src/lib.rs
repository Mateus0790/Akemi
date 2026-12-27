//! Painel desktop da Akemi, usável como biblioteca pelo executável `akemi`.

mod app;
mod envfile;
mod fetch;
mod hardware;
mod models;
pub mod project;
mod schema;
mod sidecar;

use std::path::PathBuf;

pub use project::find_root;

/// Abre o painel, achando a pasta da Akemi sozinho.
pub fn executar_painel() -> eframe::Result<()> {
    executar_painel_em(None)
}

/// Abre o painel. `pasta` aponta a raiz da Akemi quando informada.
pub fn executar_painel_em(pasta: Option<PathBuf>) -> eframe::Result<()> {
    akemi_atualizador::limpar_residuos_do_processo();
    let root = escolher_raiz(pasta);
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Painel da Akemi")
            .with_inner_size([1120.0, 760.0])
            .with_min_inner_size([860.0, 520.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Painel da Akemi",
        options,
        Box::new(move |cc| Ok(Box::new(app::PainelApp::new(cc, root)))),
    )
}

fn escolher_raiz(pasta: Option<PathBuf>) -> PathBuf {
    if let Some(path) = pasta {
        return project::find_root(&path).unwrap_or(path);
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    if let Some(root) = project::find_root(&cwd) {
        return root;
    }
    if let Some(root) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().and_then(project::find_root))
    {
        return root;
    }
    cwd
}
