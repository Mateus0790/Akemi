//! Onde a Akemi guarda dados, sessões, auditoria e skills.

use std::env;
use std::path::{Path, PathBuf};

/// Acha a pasta da Akemi: `AKEMI_HOME`, pasta com `akemi/core/config.py`, ou a pasta do executável.
pub fn raiz_akemi() -> PathBuf {
    if let Ok(home) = env::var("AKEMI_HOME") {
        let path = PathBuf::from(home);
        if !path.as_os_str().is_empty() {
            return path;
        }
    }
    if let Ok(cwd) = env::current_dir() {
        if let Some(root) = akemi_painel::find_root(&cwd) {
            return root;
        }
    }
    if let Some(root) = env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().and_then(akemi_painel::find_root))
    {
        return root;
    }
    env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

pub fn pasta_dados(raiz: &Path) -> PathBuf {
    raiz.join("data")
}

pub fn banco_sessoes(raiz: &Path) -> PathBuf {
    pasta_dados(raiz).join("sessoes.sqlite")
}

pub fn banco_registro(raiz: &Path) -> PathBuf {
    pasta_dados(raiz).join("registro.sqlite")
}

pub fn pasta_skills(raiz: &Path) -> PathBuf {
    raiz.join("skills")
}
