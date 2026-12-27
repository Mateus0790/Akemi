//! Erros tipados do orçamento e da compactação de contexto.

use thiserror::Error;

/// Falhas do crate. `OrcamentoInsuficiente` aparece quando nem as mensagens
/// obrigatórias cabem em `limite_tokens - reserva_resposta`.
#[derive(Debug, Error)]
pub enum ErroContexto {
    #[error("JSON inválido: {0}")]
    Json(#[from] serde_json::Error),

    #[error("limite_tokens deve ser maior que zero")]
    LimiteTokensInvalido,

    #[error("reserva_resposta ({reserva}) deve ser menor que limite_tokens ({limite})")]
    ReservaInvalida { reserva: u32, limite: u32 },

    #[error("limiar_compactacao_pct deve estar entre 1 e 100, veio {0}")]
    LimiarInvalido(u8),

    #[error("manter_ultimos_turnos deve ser pelo menos 1")]
    ManterTurnosInvalido,

    #[error("limite_chars_ferramenta deve ser maior que zero")]
    LimiteCharsFerramentaInvalido,

    #[error("mensagem sem id")]
    MensagemSemId,

    #[error("id de mensagem duplicado: {0}")]
    IdDuplicado(String),

    #[error("orçamento insuficiente: mensagens obrigatórias usam {obrigatorios} tokens, disponível {disponivel}")]
    OrcamentoInsuficiente { obrigatorios: u32, disponivel: u32 },

    #[error("snapshot de sessão inválido: {0}")]
    SessaoInvalida(String),
}
