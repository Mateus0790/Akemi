//! Papéis, mensagens e orçamento do contexto de conversa.

use serde::{Deserialize, Serialize};

use crate::erro::ErroContexto;

/// Papel de uma mensagem no contexto enviado ao modelo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Papel {
    Sistema,
    MemoriaDuravel,
    Resumo,
    Usuario,
    Assistente,
    ChamadaFerramenta,
    ResultadoFerramenta,
}

impl Papel {
    pub fn as_str(self) -> &'static str {
        match self {
            Papel::Sistema => "Sistema",
            Papel::MemoriaDuravel => "MemoriaDuravel",
            Papel::Resumo => "Resumo",
            Papel::Usuario => "Usuario",
            Papel::Assistente => "Assistente",
            Papel::ChamadaFerramenta => "ChamadaFerramenta",
            Papel::ResultadoFerramenta => "ResultadoFerramenta",
        }
    }

    /// Sistema e memória durável nunca saem do contexto.
    pub fn e_estrutural(self) -> bool {
        matches!(self, Papel::Sistema | Papel::MemoriaDuravel)
    }

    pub fn e_ferramenta(self) -> bool {
        matches!(self, Papel::ChamadaFerramenta | Papel::ResultadoFerramenta)
    }
}

/// Uma mensagem do histórico, com metadados de ferramenta e fixação.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mensagem {
    pub id: String,
    pub papel: Papel,
    pub conteudo: String,
    pub ferramenta: Option<String>,
    pub call_id: Option<String>,
    pub fixada: bool,
    pub timestamp_ms: i64,
}

impl Mensagem {
    pub fn nova(id: impl Into<String>, papel: Papel, conteudo: impl Into<String>, timestamp_ms: i64) -> Self {
        Self {
            id: id.into(),
            papel,
            conteudo: conteudo.into(),
            ferramenta: None,
            call_id: None,
            fixada: false,
            timestamp_ms,
        }
    }

    pub fn com_ferramenta(mut self, ferramenta: impl Into<String>, call_id: impl Into<String>) -> Self {
        self.ferramenta = Some(ferramenta.into());
        self.call_id = Some(call_id.into());
        self
    }

    pub fn fixar(mut self) -> Self {
        self.fixada = true;
        self
    }

    /// Mensagem que a compactação nunca descarta.
    pub fn e_obrigatoria(&self, e_ultimo_usuario: bool) -> bool {
        self.fixada || self.papel.e_estrutural() || e_ultimo_usuario
    }
}

/// Limites do contexto. `tokens_disponiveis` é o que sobra depois da reserva
/// da resposta; a compactação começa ao cruzar `limiar_compactacao_pct`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrcamentoContexto {
    pub limite_tokens: u32,
    pub reserva_resposta: u32,
    pub limiar_compactacao_pct: u8,
    pub manter_ultimos_turnos: u32,
    pub limite_chars_ferramenta: u32,
}

impl Default for OrcamentoContexto {
    fn default() -> Self {
        Self {
            limite_tokens: 8192,
            reserva_resposta: 1024,
            limiar_compactacao_pct: 80,
            manter_ultimos_turnos: 6,
            limite_chars_ferramenta: 1200,
        }
    }
}

impl OrcamentoContexto {
    pub fn novo(
        limite_tokens: u32,
        reserva_resposta: u32,
        limiar_compactacao_pct: u8,
        manter_ultimos_turnos: u32,
        limite_chars_ferramenta: u32,
    ) -> Result<Self, ErroContexto> {
        let orcamento = Self {
            limite_tokens,
            reserva_resposta,
            limiar_compactacao_pct,
            manter_ultimos_turnos,
            limite_chars_ferramenta,
        };
        orcamento.validar()?;
        Ok(orcamento)
    }

    pub fn validar(&self) -> Result<(), ErroContexto> {
        if self.limite_tokens == 0 {
            return Err(ErroContexto::LimiteTokensInvalido);
        }
        if self.reserva_resposta >= self.limite_tokens {
            return Err(ErroContexto::ReservaInvalida {
                reserva: self.reserva_resposta,
                limite: self.limite_tokens,
            });
        }
        if self.limiar_compactacao_pct == 0 || self.limiar_compactacao_pct > 100 {
            return Err(ErroContexto::LimiarInvalido(self.limiar_compactacao_pct));
        }
        if self.manter_ultimos_turnos == 0 {
            return Err(ErroContexto::ManterTurnosInvalido);
        }
        if self.limite_chars_ferramenta == 0 {
            return Err(ErroContexto::LimiteCharsFerramentaInvalido);
        }
        Ok(())
    }

    /// Tokens que o histórico pode ocupar, já descontada a reserva da resposta.
    pub fn tokens_disponiveis(&self) -> u32 {
        self.limite_tokens.saturating_sub(self.reserva_resposta)
    }

    /// Teto em tokens a partir do qual a compactação dispara.
    pub fn limiar_tokens(&self) -> u32 {
        let disponivel = u64::from(self.tokens_disponiveis());
        let pct = u64::from(self.limiar_compactacao_pct);
        u32::try_from(disponivel.saturating_mul(pct) / 100).unwrap_or(u32::MAX)
    }
}

/// Relatório auditável de uma passagem de `compactar`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelatorioCompactacao {
    pub tokens_antes: u32,
    pub tokens_depois: u32,
    pub mensagens_removidas: u32,
    pub saidas_ferramenta_podadas: u32,
    pub resumo_gerado: bool,
    pub houve_compactacao: bool,
    pub corte_emergencia: bool,
    pub ids_removidos: Vec<String>,
}

/// Resultado de `compactar`: histórico novo e o relatório do que mudou.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResultadoCompactacao {
    pub mensagens: Vec<Mensagem>,
    pub relatorio: RelatorioCompactacao,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn padrao_e_valido() {
        OrcamentoContexto::default().validar().unwrap();
        assert_eq!(OrcamentoContexto::default().tokens_disponiveis(), 7168);
        assert_eq!(OrcamentoContexto::default().limiar_tokens(), 5734);
    }

    #[test]
    fn rejeita_parametros_invalidos() {
        assert!(matches!(
            OrcamentoContexto::novo(0, 0, 80, 6, 1200),
            Err(ErroContexto::LimiteTokensInvalido)
        ));
        assert!(matches!(
            OrcamentoContexto::novo(100, 100, 80, 6, 1200),
            Err(ErroContexto::ReservaInvalida { .. })
        ));
        assert!(matches!(
            OrcamentoContexto::novo(100, 10, 0, 6, 1200),
            Err(ErroContexto::LimiarInvalido(0))
        ));
        assert!(matches!(
            OrcamentoContexto::novo(100, 10, 80, 0, 1200),
            Err(ErroContexto::ManterTurnosInvalido)
        ));
        assert!(matches!(
            OrcamentoContexto::novo(100, 10, 80, 6, 0),
            Err(ErroContexto::LimiteCharsFerramentaInvalido)
        ));
    }
}
