//! Descoberta da última Release no GitHub e escolha do asset da plataforma.

use serde::Deserialize;

use crate::erro::ErroAtualizacao;
use crate::versao::parse_versao;

/// Repositório padrão das Releases da Akemi.
pub const REPO_PADRAO: &str = "Mateus0790/Akemi";

/// Teto do download (pacote + somas). Recusa arquivo maior para não estourar a memória.
pub const TAMANHO_MAXIMO_DOWNLOAD: u64 = 80 * 1024 * 1024;

/// Teto do executável extraído.
pub const TAMANHO_MAXIMO_BINARIO: u64 = 80 * 1024 * 1024;

/// Nome do arquivo de somas publicado junto com os pacotes.
pub const NOME_SOMAS: &str = "SHA256SUMS.txt";

#[derive(Debug, Clone, Deserialize)]
pub struct ReleaseGithub {
    pub tag_name: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub assets: Vec<AssetGithub>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AssetGithub {
    pub name: String,
    pub browser_download_url: String,
    #[serde(default)]
    pub size: u64,
}

/// Pacote certo para o alvo em que este binário foi compilado.
pub fn nome_asset_plataforma() -> Result<&'static str, ErroAtualizacao> {
    nome_asset_para(std::env::consts::OS, std::env::consts::ARCH)
}

pub fn nome_asset_para(os: &str, arch: &str) -> Result<&'static str, ErroAtualizacao> {
    match (os, arch) {
        ("windows", "x86_64") => Ok("akemi-windows-x86_64.zip"),
        ("linux", "x86_64") => Ok("akemi-linux-x86_64.tar.gz"),
        _ => Err(ErroAtualizacao::PlataformaSemPacote(format!("{os}-{arch}"))),
    }
}

/// Nome do executável dentro do pacote.
pub fn nome_binario_plataforma() -> &'static str {
    if cfg!(windows) {
        "akemi.exe"
    } else {
        "akemi"
    }
}

/// Confere `dono/nome` sem espaço nem URL.
pub fn validar_repo(repo: &str) -> Result<&str, ErroAtualizacao> {
    let repo = repo.trim();
    let Some((dono, nome)) = repo.split_once('/') else {
        return Err(ErroAtualizacao::RepoInvalido(repo.to_string()));
    };
    let ok = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
    };
    if !ok(dono) || !ok(nome) || nome.contains('/') {
        return Err(ErroAtualizacao::RepoInvalido(repo.to_string()));
    }
    Ok(repo)
}

pub fn url_latest(repo: &str) -> Result<String, ErroAtualizacao> {
    let repo = validar_repo(repo)?;
    Ok(format!("https://api.github.com/repos/{repo}/releases/latest"))
}

pub fn parse_release(json: &str) -> Result<ReleaseGithub, ErroAtualizacao> {
    let release: ReleaseGithub =
        serde_json::from_str(json).map_err(|e| ErroAtualizacao::ReleaseInvalida(e.to_string()))?;
    if release.tag_name.trim().is_empty() {
        return Err(ErroAtualizacao::ReleaseInvalida("tag_name vazio".into()));
    }
    parse_versao(&release.tag_name)?;
    Ok(release)
}

pub fn asset_por_nome<'a>(release: &'a ReleaseGithub, nome: &str) -> Result<&'a AssetGithub, ErroAtualizacao> {
    release
        .assets
        .iter()
        .find(|a| a.name == nome)
        .ok_or_else(|| ErroAtualizacao::AssetAusente(nome.to_string()))
}

/// Só baixa HTTPS em hosts do GitHub.
pub fn url_download_segura(url: &str) -> Result<&str, ErroAtualizacao> {
    let url = url.trim();
    let Some(resto) = url.strip_prefix("https://") else {
        return Err(ErroAtualizacao::ReleaseInvalida(format!(
            "URL de download precisa ser HTTPS: {url}"
        )));
    };
    let host = resto.split('/').next().unwrap_or("");
    let permitido = host == "github.com"
        || host == "api.github.com"
        || host.ends_with(".github.com")
        || host == "objects.githubusercontent.com"
        || host.ends_with(".githubusercontent.com");
    if !permitido {
        return Err(ErroAtualizacao::ReleaseInvalida(format!(
            "host de download não permitido: {host}"
        )));
    }
    Ok(url)
}

#[cfg(test)]
mod testes {
    use super::*;

    const JSON: &str = r#"{
        "tag_name": "v0.2.0",
        "name": "Akemi 0.2.0",
        "body": "notas",
        "assets": [
            {"name": "akemi-windows-x86_64.zip", "browser_download_url": "https://github.com/Mateus0790/Akemi/releases/download/v0.2.0/akemi-windows-x86_64.zip", "size": 12},
            {"name": "SHA256SUMS.txt", "browser_download_url": "https://github.com/Mateus0790/Akemi/releases/download/v0.2.0/SHA256SUMS.txt", "size": 80}
        ]
    }"#;

    #[test]
    fn parseia_release_latest() {
        let release = parse_release(JSON).unwrap();
        assert_eq!(release.tag_name, "v0.2.0");
        assert_eq!(release.assets.len(), 2);
        let asset = asset_por_nome(&release, "akemi-windows-x86_64.zip").unwrap();
        assert!(asset.browser_download_url.contains("akemi-windows-x86_64.zip"));
    }

    #[test]
    fn recusa_json_sem_tag() {
        assert!(parse_release(r#"{"assets":[]}"#).is_err());
        assert!(parse_release("não é json").is_err());
    }

    #[test]
    fn escolhe_asset_da_plataforma() {
        assert_eq!(
            nome_asset_para("windows", "x86_64").unwrap(),
            "akemi-windows-x86_64.zip"
        );
        assert_eq!(nome_asset_para("linux", "x86_64").unwrap(), "akemi-linux-x86_64.tar.gz");
        assert!(nome_asset_para("macos", "aarch64").is_err());
    }

    #[test]
    fn valida_repo_e_url() {
        assert_eq!(validar_repo("Mateus0790/Akemi").unwrap(), "Mateus0790/Akemi");
        assert!(validar_repo("Mateus0790").is_err());
        assert!(validar_repo("https://github.com/Mateus0790/Akemi").is_err());
        assert!(url_download_segura("https://objects.githubusercontent.com/x").is_ok());
        assert!(url_download_segura("http://github.com/x").is_err());
        assert!(url_download_segura("https://evil.example/x").is_err());
    }
}
