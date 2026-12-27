//! Erros tipados do registro e da fila de confirmações.

use thiserror::Error;

/// Falhas do crate. Variantes de segurança (`OrigemPublicaBloqueada`,
/// `AprovadorNaoAutorizado`) nunca alteram a fila: o pedido público é recusado
/// e o item continua pendente para o dono.
#[derive(Debug, Error)]
pub enum ErroRegistro {
    #[error("falha no SQLite: {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("JSON inválido: {0}")]
    Json(#[from] serde_json::Error),

    #[error("origem pública bloqueada")]
    OrigemPublicaBloqueada,

    #[error("só o dono pode aprovar ou recusar")]
    AprovadorNaoAutorizado,

    #[error("confirmação não encontrada: {0}")]
    ConfirmacaoNaoEncontrada(String),

    #[error("confirmação expirada: {0}")]
    ConfirmacaoExpirada(String),

    #[error("confirmação já decidida: {0}")]
    ConfirmacaoJaDecidida(String),

    #[error("parâmetros precisam ser JSON")]
    ParametrosInvalidos,

    #[error("instante RFC 3339 inválido: {0}")]
    InstanteInvalido(String),

    #[error("valor persistido inválido: {0}")]
    ValorPersistidoInvalido(String),

    #[error("falha interna: {0}")]
    Interno(String),
}
