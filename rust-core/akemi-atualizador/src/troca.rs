//! Troca segura do executável em execução (Windows e Linux) e limpeza do `.old`.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::erro::ErroAtualizacao;

/// Caminho `arquivo.old` ao lado do executável (`akemi.exe.old`, `akemi.old`).
pub fn caminho_old(atual: &Path) -> PathBuf {
    let mut nome = atual
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_else(|| "akemi".into());
    nome.push(".old");
    atual.with_file_name(nome)
}

/// Remove em silêncio o `.old` deixado por uma atualização anterior.
pub fn limpar_residuos(atual: &Path) {
    let old = caminho_old(atual);
    let _ = fs::remove_file(old);
}

/// Limpa o `.old` do executável que está rodando. Falha ao descobrir o caminho é ignorada.
pub fn limpar_residuos_do_processo() {
    if let Ok(atual) = std::env::current_exe() {
        limpar_residuos(&atual);
    }
}

/// Substitui `atual` pelo conteúdo novo. No Windows, passa por `.old` e faz rollback se falhar.
pub fn substituir_executavel(atual: &Path, novo_bytes: &[u8]) -> Result<(), ErroAtualizacao> {
    if novo_bytes.is_empty() {
        return Err(ErroAtualizacao::TamanhoInvalido(0));
    }
    let dir = atual
        .parent()
        .ok_or_else(|| ErroAtualizacao::Troca(format!("executável sem pasta: {}", atual.display())))?;
    let tmp = dir.join(format!(".akemi-novo-{}", std::process::id()));
    gravar_temporario(&tmp, novo_bytes)?;

    let resultado = if cfg!(windows) {
        trocar_windows(atual, &tmp)
    } else {
        trocar_unix(atual, &tmp)
    };

    if resultado.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    resultado
}

fn gravar_temporario(tmp: &Path, bytes: &[u8]) -> Result<(), ErroAtualizacao> {
    let mut arquivo = fs::File::create(tmp).map_err(|e| ErroAtualizacao::disco(tmp, e))?;
    arquivo.write_all(bytes).map_err(|e| ErroAtualizacao::disco(tmp, e))?;
    arquivo.sync_all().map_err(|e| ErroAtualizacao::disco(tmp, e))?;
    Ok(())
}

fn trocar_windows(atual: &Path, tmp: &Path) -> Result<(), ErroAtualizacao> {
    let old = caminho_old(atual);
    if old.exists() {
        fs::remove_file(&old).map_err(|e| ErroAtualizacao::disco(&old, e))?;
    }
    fs::rename(atual, &old)
        .map_err(|e| ErroAtualizacao::Troca(format!("não renomeei {} para {}: {e}", atual.display(), old.display())))?;
    match fs::rename(tmp, atual) {
        Ok(()) => {
            // O processo ainda pode estar rodando a partir do `.old`; a limpeza fica para o próximo start.
            Ok(())
        }
        Err(erro_novo) => match fs::rename(&old, atual) {
            Ok(()) => Err(ErroAtualizacao::Troca(format!(
                "não coloquei o executável novo: {erro_novo}; voltei o anterior"
            ))),
            Err(erro_rollback) => Err(ErroAtualizacao::Troca(format!(
                "falhou a troca ({erro_novo}) e o rollback ({erro_rollback}); o anterior está em {}",
                old.display()
            ))),
        },
    }
}

fn trocar_unix(atual: &Path, tmp: &Path) -> Result<(), ErroAtualizacao> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perm = fs::Permissions::from_mode(0o755);
        fs::set_permissions(tmp, perm).map_err(|e| ErroAtualizacao::disco(tmp, e))?;
    }
    fs::rename(tmp, atual)
        .map_err(|e| ErroAtualizacao::Troca(format!("não substituí {} de forma atômica: {e}", atual.display())))?;
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn troca_o_executavel_no_diretorio_temporario() {
        let dir = tempdir().unwrap();
        let atual = dir.path().join(if cfg!(windows) { "akemi.exe" } else { "akemi" });
        fs::write(&atual, b"versao-antiga").unwrap();
        substituir_executavel(&atual, b"versao-nova").unwrap();
        assert_eq!(fs::read(&atual).unwrap(), b"versao-nova");
        if cfg!(windows) {
            assert_eq!(fs::read(caminho_old(&atual)).unwrap(), b"versao-antiga");
            limpar_residuos(&atual);
            assert!(!caminho_old(&atual).exists());
        } else {
            assert!(!caminho_old(&atual).exists());
        }
    }

    #[test]
    fn rollback_windows_quando_o_novo_nao_entra() {
        if !cfg!(windows) {
            return;
        }
        let dir = tempdir().unwrap();
        let atual = dir.path().join("akemi.exe");
        fs::write(&atual, b"versao-antiga").unwrap();
        // Sem o temporário, o rename para akemi.exe falha e o .old volta.
        let tmp = dir.path().join("nao-existe.tmp");
        let err = trocar_windows(&atual, &tmp).unwrap_err();
        assert!(matches!(err, ErroAtualizacao::Troca(_)));
        assert_eq!(fs::read(&atual).unwrap(), b"versao-antiga");
        assert!(!caminho_old(&atual).exists());
    }

    #[test]
    fn limpa_old_remanescente() {
        let dir = tempdir().unwrap();
        let atual = dir.path().join(if cfg!(windows) { "akemi.exe" } else { "akemi" });
        fs::write(&atual, b"atual").unwrap();
        let old = caminho_old(&atual);
        fs::write(&old, b"velho").unwrap();
        limpar_residuos(&atual);
        assert!(!old.exists());
        assert_eq!(fs::read(&atual).unwrap(), b"atual");
    }

    #[cfg(unix)]
    #[test]
    fn linux_preserva_permissao_executavel() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempdir().unwrap();
        let atual = dir.path().join("akemi");
        fs::write(&atual, b"antiga").unwrap();
        substituir_executavel(&atual, b"nova").unwrap();
        let modo = fs::metadata(&atual).unwrap().permissions().mode() & 0o777;
        assert_eq!(modo, 0o755);
    }
}
