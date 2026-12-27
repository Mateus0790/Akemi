//! Auto-atualização da Akemi a partir das GitHub Releases.
//!
//! Consulta `releases/latest`, compara a tag com semver, baixa o pacote da
//! plataforma e o `SHA256SUMS.txt`, recusa instalar se o hash não bater e
//! troca o executável com rollback no Windows.

mod erro;
mod extrair;
mod github;
mod somas;
mod troca;
mod versao;

use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub use crate::erro::ErroAtualizacao;
pub use crate::extrair::extrair_binario;
pub use crate::github::{
    nome_asset_para, nome_asset_plataforma, nome_binario_plataforma, parse_release, validar_repo, AssetGithub,
    ReleaseGithub, NOME_SOMAS, REPO_PADRAO, TAMANHO_MAXIMO_BINARIO, TAMANHO_MAXIMO_DOWNLOAD,
};
pub use crate::somas::{conferir_sha256, hash_esperado, sha256_hex};
pub use crate::troca::{caminho_old, limpar_residuos, limpar_residuos_do_processo, substituir_executavel};
pub use crate::versao::{e_mais_nova, parse_versao};

/// Resultado da checagem, sem baixar o pacote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelatorioChecagem {
    pub versao_atual: String,
    pub versao_remota: String,
    pub tag: String,
    pub tem_atualizacao: bool,
    pub asset: String,
    pub notas: Option<String>,
}

/// Resultado da aplicação: ou já estava atualizado, ou o binário novo já está no lugar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoAplicacao {
    JaAtualizado(RelatorioChecagem),
    Atualizado {
        relatorio: RelatorioChecagem,
        executavel: PathBuf,
    },
}

/// Cliente HTTP mínimo, para os testes injetarem respostas sem rede.
pub trait ClienteHttp {
    fn get_texto(&self, url: &str, user_agent: &str) -> Result<String, ErroAtualizacao>;
    fn get_bytes(&self, url: &str, user_agent: &str) -> Result<Vec<u8>, ErroAtualizacao>;
}

/// Cliente real com `ureq` e `User-Agent: akemi/<versao>`.
#[derive(Debug, Default, Clone, Copy)]
pub struct ClienteUreq;

impl ClienteHttp for ClienteUreq {
    fn get_texto(&self, url: &str, user_agent: &str) -> Result<String, ErroAtualizacao> {
        let resposta = agente(user_agent)
            .get(url)
            .set("Accept", "application/vnd.github+json")
            .call()
            .map_err(|e| ErroAtualizacao::Rede(e.to_string()))?;
        resposta.into_string().map_err(|e| ErroAtualizacao::Rede(e.to_string()))
    }

    fn get_bytes(&self, url: &str, user_agent: &str) -> Result<Vec<u8>, ErroAtualizacao> {
        let url = crate::github::url_download_segura(url)?;
        let resposta = agente(user_agent)
            .get(url)
            .call()
            .map_err(|e| ErroAtualizacao::Rede(e.to_string()))?;
        if let Some(len) = resposta.header("Content-Length").and_then(|v| v.parse::<u64>().ok()) {
            if len > TAMANHO_MAXIMO_DOWNLOAD {
                return Err(ErroAtualizacao::Mensagem(format!(
                    "download grande demais ({len} bytes)"
                )));
            }
        }
        let mut bytes = Vec::new();
        resposta
            .into_reader()
            .take(TAMANHO_MAXIMO_DOWNLOAD + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| ErroAtualizacao::Rede(e.to_string()))?;
        if bytes.len() as u64 > TAMANHO_MAXIMO_DOWNLOAD {
            return Err(ErroAtualizacao::Mensagem("download grande demais".into()));
        }
        Ok(bytes)
    }
}

fn agente(user_agent: &str) -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout(Duration::from_secs(120))
        .user_agent(user_agent)
        .build()
}

fn user_agent(versao: &str) -> String {
    format!("akemi/{versao}")
}

/// Consulta a última Release e compara com `versao_atual`.
pub fn checar(repo: &str, versao_atual: &str) -> Result<RelatorioChecagem, ErroAtualizacao> {
    checar_com(&ClienteUreq, repo, versao_atual)
}

pub fn checar_com(
    cliente: &dyn ClienteHttp,
    repo: &str,
    versao_atual: &str,
) -> Result<RelatorioChecagem, ErroAtualizacao> {
    let url = crate::github::url_latest(repo)?;
    let json = cliente.get_texto(&url, &user_agent(versao_atual))?;
    relatorio_de_json(&json, versao_atual)
}

pub fn relatorio_de_json(json: &str, versao_atual: &str) -> Result<RelatorioChecagem, ErroAtualizacao> {
    let release = parse_release(json)?;
    let asset = nome_asset_plataforma()?.to_string();
    crate::github::asset_por_nome(&release, &asset)?;
    crate::github::asset_por_nome(&release, NOME_SOMAS)?;
    let tem_atualizacao = e_mais_nova(versao_atual, &release.tag_name)?;
    let versao_remota = parse_versao(&release.tag_name)?.to_string();
    Ok(RelatorioChecagem {
        versao_atual: versao_atual.to_string(),
        versao_remota,
        tag: release.tag_name,
        tem_atualizacao,
        asset,
        notas: release.body.filter(|s| !s.trim().is_empty()),
    })
}

/// Baixa, verifica e troca o executável em `destino` (normalmente o processo atual).
pub fn aplicar(repo: &str, versao_atual: &str, destino: &Path) -> Result<ResultadoAplicacao, ErroAtualizacao> {
    aplicar_com(&ClienteUreq, repo, versao_atual, destino, &mut |_| {})
}

pub fn aplicar_com(
    cliente: &dyn ClienteHttp,
    repo: &str,
    versao_atual: &str,
    destino: &Path,
    progresso: &mut dyn FnMut(&str),
) -> Result<ResultadoAplicacao, ErroAtualizacao> {
    progresso("consultando a última Release no GitHub…");
    let url = crate::github::url_latest(repo)?;
    let json = cliente.get_texto(&url, &user_agent(versao_atual))?;
    let relatorio = relatorio_de_json(&json, versao_atual)?;
    if !relatorio.tem_atualizacao {
        progresso("já está na versão mais recente.");
        return Ok(ResultadoAplicacao::JaAtualizado(relatorio));
    }

    let release = parse_release(&json)?;
    let asset = crate::github::asset_por_nome(&release, &relatorio.asset)?;
    let somas_asset = crate::github::asset_por_nome(&release, NOME_SOMAS)?;

    progresso("baixando SHA256SUMS.txt…");
    let somas_bytes = cliente.get_bytes(&somas_asset.browser_download_url, &user_agent(versao_atual))?;
    let somas = String::from_utf8(somas_bytes)
        .map_err(|_| ErroAtualizacao::Mensagem("SHA256SUMS.txt não é texto UTF-8".into()))?;

    progresso(&format!("baixando {}…", relatorio.asset));
    let pacote = cliente.get_bytes(&asset.browser_download_url, &user_agent(versao_atual))?;

    progresso("conferindo SHA-256…");
    conferir_sha256(&pacote, &somas, &relatorio.asset)?;

    progresso("extraindo o executável…");
    let binario = extrair_binario(&pacote, &relatorio.asset)?;

    progresso("trocando o executável…");
    substituir_executavel(destino, &binario)?;
    progresso("atualização aplicada; reinicie a Akemi.");
    Ok(ResultadoAplicacao::Atualizado {
        relatorio,
        executavel: destino.to_path_buf(),
    })
}

/// Aplica no executável do processo atual.
pub fn aplicar_no_processo(repo: &str, versao_atual: &str) -> Result<ResultadoAplicacao, ErroAtualizacao> {
    let destino = std::env::current_exe().map_err(|e| ErroAtualizacao::Troca(e.to_string()))?;
    aplicar(repo, versao_atual, &destino)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::github::nome_asset_plataforma;
    use std::collections::HashMap;
    use std::io::{Cursor, Write};
    use tempfile::tempdir;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    struct ClienteFalso {
        texto: HashMap<String, String>,
        bytes: HashMap<String, Vec<u8>>,
    }

    impl ClienteHttp for ClienteFalso {
        fn get_texto(&self, url: &str, _user_agent: &str) -> Result<String, ErroAtualizacao> {
            self.texto
                .get(url)
                .cloned()
                .ok_or_else(|| ErroAtualizacao::Rede(format!("sem fixture para {url}")))
        }

        fn get_bytes(&self, url: &str, _user_agent: &str) -> Result<Vec<u8>, ErroAtualizacao> {
            self.bytes
                .get(url)
                .cloned()
                .ok_or_else(|| ErroAtualizacao::Rede(format!("sem fixture para {url}")))
        }
    }

    fn zip_windows(conteudo: &[u8]) -> Vec<u8> {
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut zip = ZipWriter::new(&mut cursor);
            zip.start_file("akemi.exe", SimpleFileOptions::default()).unwrap();
            zip.write_all(conteudo).unwrap();
            zip.finish().unwrap();
        }
        cursor.into_inner()
    }

    fn tar_linux(conteudo: &[u8]) -> Vec<u8> {
        let mut tar_bytes = Vec::new();
        {
            let mut builder = tar::Builder::new(&mut tar_bytes);
            let mut header = tar::Header::new_gnu();
            header.set_size(conteudo.len() as u64);
            header.set_mode(0o755);
            header.set_cksum();
            builder.append_data(&mut header, "akemi", conteudo).unwrap();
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

    fn pacote_da_plataforma(conteudo: &[u8]) -> Vec<u8> {
        if cfg!(windows) {
            zip_windows(conteudo)
        } else {
            tar_linux(conteudo)
        }
    }

    fn fixture(tag: &str, pacote: &[u8], somas: Option<&str>) -> ClienteFalso {
        let asset = nome_asset_plataforma().unwrap();
        let url_asset = format!("https://github.com/Mateus0790/Akemi/releases/download/{tag}/{asset}");
        let url_somas = format!("https://github.com/Mateus0790/Akemi/releases/download/{tag}/SHA256SUMS.txt");
        let mut assets = format!(
            r#"{{"name":"{asset}","browser_download_url":"{url_asset}","size":{}}}"#,
            pacote.len()
        );
        if somas.is_some() {
            assets.push_str(&format!(
                r#",{{"name":"SHA256SUMS.txt","browser_download_url":"{url_somas}","size":80}}"#
            ));
        }
        let json = format!(r#"{{"tag_name":"{tag}","assets":[{assets}]}}"#);
        let mut texto = HashMap::new();
        texto.insert(crate::github::url_latest(REPO_PADRAO).unwrap(), json);
        let mut bytes = HashMap::new();
        bytes.insert(url_asset, pacote.to_vec());
        if let Some(somas) = somas {
            bytes.insert(url_somas, somas.as_bytes().to_vec());
        }
        ClienteFalso { texto, bytes }
    }

    #[test]
    fn checagem_detecta_versao_nova_sem_rede() {
        let pacote = pacote_da_plataforma(b"novo");
        let cliente = fixture("v0.2.0", &pacote, Some("unused"));
        let relatorio = checar_com(&cliente, REPO_PADRAO, "0.1.0").unwrap();
        assert!(relatorio.tem_atualizacao);
        assert_eq!(relatorio.versao_remota, "0.2.0");
    }

    #[test]
    fn checagem_reconhece_ja_atualizado() {
        let pacote = pacote_da_plataforma(b"igual");
        let cliente = fixture("v0.1.0", &pacote, Some("unused"));
        let relatorio = checar_com(&cliente, REPO_PADRAO, "0.1.0").unwrap();
        assert!(!relatorio.tem_atualizacao);
    }

    #[test]
    fn aplica_quando_hash_bate() {
        let pacote = pacote_da_plataforma(b"binario-novo");
        let asset = nome_asset_plataforma().unwrap();
        let somas = format!("{}  {asset}\n", sha256_hex(&pacote));
        let cliente = fixture("v0.2.0", &pacote, Some(&somas));
        let dir = tempdir().unwrap();
        let destino = dir.path().join(if cfg!(windows) { "akemi.exe" } else { "akemi" });
        std::fs::write(&destino, b"binario-antigo").unwrap();
        let resultado = aplicar_com(&cliente, REPO_PADRAO, "0.1.0", &destino, &mut |_| {}).unwrap();
        assert!(matches!(resultado, ResultadoAplicacao::Atualizado { .. }));
        assert_eq!(std::fs::read(&destino).unwrap(), b"binario-novo");
    }

    #[test]
    fn recusa_instalar_com_hash_errado() {
        let pacote = pacote_da_plataforma(b"binario-novo");
        let asset = nome_asset_plataforma().unwrap();
        let somas = format!("{}  {asset}\n", "ab".repeat(32));
        let cliente = fixture("v0.2.0", &pacote, Some(&somas));
        let dir = tempdir().unwrap();
        let destino = dir.path().join(if cfg!(windows) { "akemi.exe" } else { "akemi" });
        std::fs::write(&destino, b"binario-antigo").unwrap();
        let err = aplicar_com(&cliente, REPO_PADRAO, "0.1.0", &destino, &mut |_| {}).unwrap_err();
        assert!(matches!(err, ErroAtualizacao::HashInvalido { .. }));
        assert_eq!(std::fs::read(&destino).unwrap(), b"binario-antigo");
    }

    #[test]
    fn recusa_instalar_sem_sha256sums() {
        let pacote = pacote_da_plataforma(b"binario-novo");
        let cliente = fixture("v0.2.0", &pacote, None);
        let err = checar_com(&cliente, REPO_PADRAO, "0.1.0").unwrap_err();
        assert!(matches!(err, ErroAtualizacao::AssetAusente(_)));
    }
}
