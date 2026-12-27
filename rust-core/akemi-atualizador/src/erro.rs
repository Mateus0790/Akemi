//! Erros da auto-atualização. Mensagens em português, sem pânico.

use std::path::PathBuf;

/// Falha ao checar, baixar, verificar ou aplicar uma atualização.
#[derive(Debug, thiserror::Error)]
pub enum ErroAtualizacao {
    #[error("{0}")]
    Mensagem(String),
    #[error("repositório inválido: {0} (use dono/nome)")]
    RepoInvalido(String),
    #[error("não consegui falar com o GitHub: {0}")]
    Rede(String),
    #[error("a Release do GitHub veio incompleta: {0}")]
    ReleaseInvalida(String),
    #[error("versão inválida ({origem}): {valor}")]
    VersaoInvalida { origem: &'static str, valor: String },
    #[error("esta plataforma ({0}) ainda não tem pacote de atualização")]
    PlataformaSemPacote(String),
    #[error("a Release não traz o arquivo {0}")]
    AssetAusente(String),
    #[error("SHA256SUMS.txt ausente na Release: a instalação foi recusada")]
    SomasAusentes,
    #[error("SHA256SUMS.txt não lista {0}: a instalação foi recusada")]
    HashAusente(String),
    #[error("o SHA-256 de {arquivo} não bate (esperado {esperado}, obtido {obtido}): a instalação foi recusada")]
    HashInvalido {
        arquivo: String,
        esperado: String,
        obtido: String,
    },
    #[error("o pacote não contém o executável {0}")]
    BinarioAusente(String),
    #[error("caminho inseguro no pacote: {0}")]
    CaminhoInseguro(String),
    #[error("o executável extraído tem tamanho inválido ({0} bytes)")]
    TamanhoInvalido(u64),
    #[error("não consegui trocar o executável: {0}")]
    Troca(String),
    #[error("falha de disco em {caminho}: {motivo}")]
    Disco { caminho: PathBuf, motivo: String },
}

impl ErroAtualizacao {
    pub fn disco(caminho: impl Into<PathBuf>, erro: impl std::fmt::Display) -> Self {
        Self::Disco {
            caminho: caminho.into(),
            motivo: erro.to_string(),
        }
    }
}
