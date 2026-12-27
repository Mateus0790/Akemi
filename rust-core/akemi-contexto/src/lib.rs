//! Orçamento e compactação determinística do contexto de conversa da Akemi.
//!
//! O motor estima tokens, poda saídas longas de ferramentas, resume turnos
//! antigos e devolve um relatório auditável. Não chama modelo nenhum: a
//! compactação estrutural é local e repetível.
//!
//! ```
//! use akemi_contexto::{compactar, Mensagem, OrcamentoContexto, Papel};
//!
//! let mensagens = vec![
//!     Mensagem::nova("sys", Papel::Sistema, "Você é a Akemi.", 1),
//!     Mensagem::nova("u1", Papel::Usuario, "Que horas são?", 2),
//! ];
//! let resultado = compactar(&mensagens, &OrcamentoContexto::default()).unwrap();
//! assert_eq!(resultado.mensagens.len(), 2);
//! ```

mod compactar;
mod erro;
mod sessao;
mod tipos;
mod tokens;

pub use crate::compactar::compactar_com;
pub use crate::erro::ErroContexto;
pub use crate::sessao::SessaoCompactada;
pub use crate::tipos::{Mensagem, OrcamentoContexto, Papel, RelatorioCompactacao, ResultadoCompactacao};
pub use crate::tokens::{ContadorTokens, EstimadorTokens};

use crate::tokens::EstimadorTokens as EstimadorPadrao;

/// Compacta o histórico com o estimador padrão de tokens.
pub fn compactar(mensagens: &[Mensagem], orcamento: &OrcamentoContexto) -> Result<ResultadoCompactacao, ErroContexto> {
    compactar_com(mensagens, orcamento, &EstimadorPadrao::padrao())
}
