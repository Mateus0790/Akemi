//! Erros tipados do motor de sessões.

use thiserror::Error;

/// Falhas do crate. Variantes de transição (`SessaoArquivada`,
/// `TransicaoInvalida`) nunca gravam evento: o log append-only permanece
/// como estava.
#[derive(Debug, Error)]
pub enum ErroSessao {
    #[error("falha no SQLite: {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("JSON inválido: {0}")]
    Json(#[from] serde_json::Error),

    #[error("sessão não encontrada: {0}")]
    SessaoNaoEncontrada(String),

    #[error("sessão arquivada: {0}")]
    SessaoArquivada(String),

    #[error("transição inválida: status {status}, evento {evento}")]
    TransicaoInvalida { status: String, evento: String },

    #[error("evento inválido: {0}")]
    EventoInvalido(String),

    #[error("seq inválido: {0}")]
    SeqInvalido(String),

    #[error("campo vazio: {0}")]
    CampoVazio(&'static str),

    #[error("argumentos da ferramenta precisam ser JSON")]
    ArgumentosInvalidos,

    #[error("valor persistido inválido: {0}")]
    ValorPersistidoInvalido(String),

    #[error("falha interna: {0}")]
    Interno(String),
}
