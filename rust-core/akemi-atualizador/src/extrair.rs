//! Extração só do executável esperado, com proteção contra path traversal / Zip Slip.

use std::io::{Cursor, Read};
use std::path::{Component, Path};

use crate::erro::ErroAtualizacao;
use crate::github::{nome_binario_plataforma, TAMANHO_MAXIMO_BINARIO};

/// Extrai `akemi.exe` ou `akemi` do zip/tar.gz, conforme a extensão do pacote.
pub fn extrair_binario(pacote: &[u8], nome_pacote: &str) -> Result<Vec<u8>, ErroAtualizacao> {
    extrair_binario_nomeado(pacote, nome_pacote, nome_binario_plataforma())
}

pub fn extrair_binario_nomeado(
    pacote: &[u8],
    nome_pacote: &str,
    nome_binario: &str,
) -> Result<Vec<u8>, ErroAtualizacao> {
    if nome_pacote.ends_with(".zip") {
        extrair_de_zip(pacote, nome_binario)
    } else if nome_pacote.ends_with(".tar.gz") || nome_pacote.ends_with(".tgz") {
        extrair_de_tar_gz(pacote, nome_binario)
    } else {
        Err(ErroAtualizacao::Mensagem(format!(
            "formato de pacote não suportado: {nome_pacote}"
        )))
    }
}

fn nome_arquivo_seguro(caminho: &Path) -> Result<&str, ErroAtualizacao> {
    if caminho.as_os_str().is_empty() {
        return Err(ErroAtualizacao::CaminhoInseguro("(vazio)".into()));
    }
    for componente in caminho.components() {
        match componente {
            Component::Normal(_) | Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(ErroAtualizacao::CaminhoInseguro(caminho.display().to_string()));
            }
        }
    }
    caminho
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| ErroAtualizacao::CaminhoInseguro(caminho.display().to_string()))
}

fn conferir_tamanho(tamanho: u64) -> Result<(), ErroAtualizacao> {
    if tamanho == 0 || tamanho > TAMANHO_MAXIMO_BINARIO {
        Err(ErroAtualizacao::TamanhoInvalido(tamanho))
    } else {
        Ok(())
    }
}

fn extrair_de_zip(pacote: &[u8], nome_binario: &str) -> Result<Vec<u8>, ErroAtualizacao> {
    let cursor = Cursor::new(pacote);
    let mut arquivo =
        zip::ZipArchive::new(cursor).map_err(|e| ErroAtualizacao::Mensagem(format!("zip inválido: {e}")))?;
    arquivo
        .validate_header_consistency()
        .map_err(|e| ErroAtualizacao::Mensagem(format!("zip com cabeçalhos inconsistentes: {e}")))?;
    for i in 0..arquivo.len() {
        let mut entrada = arquivo
            .by_index(i)
            .map_err(|e| ErroAtualizacao::Mensagem(format!("não li o zip: {e}")))?;
        let nome_bruto = entrada
            .name()
            .map(|n| n.into_owned())
            .unwrap_or_else(|_| "<nome inválido>".into());
        if entrada.is_symlink() {
            return Err(ErroAtualizacao::CaminhoInseguro(nome_bruto));
        }
        if entrada.is_dir() {
            continue;
        }
        // enclosed_name recusa `..`, caminho absoluto e byte NUL.
        let Some(seguro) = entrada.enclosed_name() else {
            return Err(ErroAtualizacao::CaminhoInseguro(nome_bruto));
        };
        let nome = nome_arquivo_seguro(&seguro)?;
        if nome != nome_binario {
            continue;
        }
        conferir_tamanho(entrada.size())?;
        let mut bytes = Vec::new();
        entrada
            .read_to_end(&mut bytes)
            .map_err(|e| ErroAtualizacao::Mensagem(format!("não extraí {nome_binario}: {e}")))?;
        conferir_tamanho(bytes.len() as u64)?;
        return Ok(bytes);
    }
    Err(ErroAtualizacao::BinarioAusente(nome_binario.to_string()))
}

fn extrair_de_tar_gz(pacote: &[u8], nome_binario: &str) -> Result<Vec<u8>, ErroAtualizacao> {
    let decoder = flate2::read::GzDecoder::new(Cursor::new(pacote));
    let mut arquivo = tar::Archive::new(decoder);
    let entradas = arquivo
        .entries()
        .map_err(|e| ErroAtualizacao::Mensagem(format!("tar.gz inválido: {e}")))?;
    for entrada in entradas {
        let mut entrada = entrada.map_err(|e| ErroAtualizacao::Mensagem(format!("não li o tar.gz: {e}")))?;
        let caminho = match entrada.path() {
            Ok(c) => c.into_owned(),
            Err(_) => {
                return Err(ErroAtualizacao::CaminhoInseguro("caminho recusado no tar.gz".into()));
            }
        };
        let nome = match nome_arquivo_seguro(&caminho) {
            Ok(n) => n.to_string(),
            Err(_) => {
                return Err(ErroAtualizacao::CaminhoInseguro(caminho.display().to_string()));
            }
        };
        if entrada.header().entry_type().is_dir() {
            continue;
        }
        if !entrada.header().entry_type().is_file() {
            continue;
        }
        if nome != nome_binario {
            continue;
        }
        let tamanho = entrada.size();
        conferir_tamanho(tamanho)?;
        let mut bytes = Vec::new();
        entrada
            .read_to_end(&mut bytes)
            .map_err(|e| ErroAtualizacao::Mensagem(format!("não extraí {nome_binario}: {e}")))?;
        conferir_tamanho(bytes.len() as u64)?;
        return Ok(bytes);
    }
    Err(ErroAtualizacao::BinarioAusente(nome_binario.to_string()))
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    fn zip_com(nome: &str, conteudo: &[u8]) -> Vec<u8> {
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut zip = ZipWriter::new(&mut cursor);
            zip.start_file(nome, SimpleFileOptions::default()).unwrap();
            zip.write_all(conteudo).unwrap();
            zip.finish().unwrap();
        }
        cursor.into_inner()
    }

    fn tar_gz_com(nome: &str, conteudo: &[u8]) -> Vec<u8> {
        tar_gz_com_bytes(nome.as_bytes(), conteudo, false)
    }

    fn tar_gz_com_bytes(nome: &[u8], conteudo: &[u8], bruto: bool) -> Vec<u8> {
        let mut tar_bytes = Vec::new();
        {
            let mut builder = tar::Builder::new(&mut tar_bytes);
            let mut header = tar::Header::new_gnu();
            header.set_size(conteudo.len() as u64);
            header.set_mode(0o755);
            if bruto {
                let gnu = header.as_gnu_mut().expect("header gnu");
                gnu.name[..nome.len()].copy_from_slice(nome);
            }
            header.set_cksum();
            if bruto {
                builder.append(&header, conteudo).unwrap();
            } else {
                builder
                    .append_data(&mut header, std::str::from_utf8(nome).unwrap(), conteudo)
                    .unwrap();
            }
            builder.finish().unwrap();
        }
        let mut gz = Vec::new();
        {
            let mut encoder = flate2::write::GzEncoder::new(&mut gz, flate2::Compression::default());
            encoder.write_all(&tar_bytes).unwrap();
            encoder.finish().unwrap();
        }
        gz
    }

    #[test]
    fn extrai_so_o_binario_do_zip() {
        let zip = zip_com("pasta/akemi.exe", b"novo-exe");
        let bytes = extrair_binario_nomeado(&zip, "akemi-windows-x86_64.zip", "akemi.exe").unwrap();
        assert_eq!(bytes, b"novo-exe");
    }

    #[test]
    fn recusa_zip_slip() {
        let zip = zip_com("../akemi.exe", b"malware");
        let err = extrair_binario_nomeado(&zip, "akemi-windows-x86_64.zip", "akemi.exe").unwrap_err();
        assert!(matches!(err, ErroAtualizacao::CaminhoInseguro(_)));
    }

    #[test]
    fn recusa_zip_sem_o_binario() {
        let zip = zip_com("README.md", b"oi");
        let err = extrair_binario_nomeado(&zip, "akemi-windows-x86_64.zip", "akemi.exe").unwrap_err();
        assert!(matches!(err, ErroAtualizacao::BinarioAusente(_)));
    }

    #[test]
    fn recusa_binario_vazio() {
        let zip = zip_com("akemi.exe", b"");
        let err = extrair_binario_nomeado(&zip, "akemi-windows-x86_64.zip", "akemi.exe").unwrap_err();
        assert!(matches!(err, ErroAtualizacao::TamanhoInvalido(0)));
    }

    #[test]
    fn extrai_so_o_binario_do_tar_gz() {
        let pacote = tar_gz_com("akemi", b"novo-linux");
        let bytes = extrair_binario_nomeado(&pacote, "akemi-linux-x86_64.tar.gz", "akemi").unwrap();
        assert_eq!(bytes, b"novo-linux");
    }

    #[test]
    fn recusa_tar_slip() {
        let pacote = tar_gz_com_bytes(b"../akemi", b"malware", true);
        let err = extrair_binario_nomeado(&pacote, "akemi-linux-x86_64.tar.gz", "akemi").unwrap_err();
        assert!(matches!(err, ErroAtualizacao::CaminhoInseguro(_)));
    }
}
