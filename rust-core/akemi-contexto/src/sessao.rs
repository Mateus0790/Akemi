//! Snapshot serializável de uma sessão já compactada.

use serde::{Deserialize, Serialize};

use crate::compactar::compactar_com;
use crate::erro::ErroContexto;
use crate::tipos::{Mensagem, OrcamentoContexto, Papel};
use crate::tokens::{ContadorTokens, EstimadorTokens};

/// Sessão pronta para gravar e restaurar: resumo acumulado, turnos recentes
/// e o orçamento usado na última compactação.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessaoCompactada {
    pub versao: u32,
    /// Histórico completo depois da compactação. É a fonte da restauração.
    pub mensagens: Vec<Mensagem>,
    pub contexto_fixo: Vec<Mensagem>,
    pub resumo_acumulado: Option<Mensagem>,
    pub turnos_recentes: Vec<Mensagem>,
    pub orcamento: OrcamentoContexto,
}

impl SessaoCompactada {
    pub const VERSAO: u32 = 1;

    /// Compacta e captura o snapshot com o estimador padrão.
    pub fn capturar(mensagens: &[Mensagem], orcamento: &OrcamentoContexto) -> Result<Self, ErroContexto> {
        Self::capturar_com(mensagens, orcamento, &EstimadorTokens::padrao())
    }

    pub fn capturar_com(
        mensagens: &[Mensagem],
        orcamento: &OrcamentoContexto,
        contador: &dyn ContadorTokens,
    ) -> Result<Self, ErroContexto> {
        let resultado = compactar_com(mensagens, orcamento, contador)?;
        Self::de_mensagens(&resultado.mensagens, orcamento)
    }

    /// Monta o snapshot a partir de um histórico já compactado, sem compactar de novo.
    pub fn de_mensagens(mensagens: &[Mensagem], orcamento: &OrcamentoContexto) -> Result<Self, ErroContexto> {
        orcamento.validar()?;
        let mut contexto_fixo = Vec::new();
        let mut resumo_acumulado = None;
        let mut resto = Vec::new();

        for mensagem in mensagens {
            if mensagem.papel.e_estrutural() {
                contexto_fixo.push(mensagem.clone());
            } else if mensagem.papel == Papel::Resumo {
                resumo_acumulado = Some(mensagem.clone());
                resto.push(mensagem.clone());
            } else {
                resto.push(mensagem.clone());
            }
        }

        let turnos_recentes = recortar_turnos_recentes(&resto, orcamento.manter_ultimos_turnos);
        Ok(Self {
            versao: Self::VERSAO,
            mensagens: mensagens.to_vec(),
            contexto_fixo,
            resumo_acumulado,
            turnos_recentes,
            orcamento: orcamento.clone(),
        })
    }

    pub fn para_json(&self) -> Result<String, ErroContexto> {
        Ok(serde_json::to_string_pretty(self)?)
    }

    pub fn de_json(texto: &str) -> Result<Self, ErroContexto> {
        let sessao: Self = serde_json::from_str(texto)?;
        if sessao.versao != Self::VERSAO {
            return Err(ErroContexto::SessaoInvalida(format!(
                "versão {} não suportada",
                sessao.versao
            )));
        }
        sessao.orcamento.validar()?;
        Ok(sessao)
    }

    /// Reconstrói o histórico completo salvo no snapshot.
    pub fn restaurar(&self) -> Vec<Mensagem> {
        self.mensagens.clone()
    }
}

fn recortar_turnos_recentes(mensagens: &[Mensagem], manter: u32) -> Vec<Mensagem> {
    let mut inicios = Vec::new();
    for (i, mensagem) in mensagens.iter().enumerate() {
        if mensagem.papel == Papel::Usuario {
            inicios.push(i);
        }
    }
    if inicios.is_empty() {
        return mensagens.to_vec();
    }
    let manter = usize::try_from(manter).unwrap_or(usize::MAX);
    let inicio_janela = inicios.len().saturating_sub(manter);
    let corte = inicios[inicio_janela];
    mensagens[corte..].to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_ida_e_volta() {
        let msgs = vec![
            Mensagem::nova("sys", Papel::Sistema, "persona", 1),
            Mensagem::nova("mem", Papel::MemoriaDuravel, "fato", 2),
            Mensagem::nova("res", Papel::Resumo, "resumo_compactacao\nturnos=2", 3),
            Mensagem::nova("u1", Papel::Usuario, "oi", 4),
            Mensagem::nova("a1", Papel::Assistente, "olá", 5),
        ];
        let orcamento = OrcamentoContexto::default();
        let sessao = SessaoCompactada::de_mensagens(&msgs, &orcamento).unwrap();
        let json = sessao.para_json().unwrap();
        let de_volta = SessaoCompactada::de_json(&json).unwrap();
        assert_eq!(sessao, de_volta);
        assert_eq!(de_volta.restaurar(), msgs);
        assert!(json.contains("resumo_acumulado"));
        assert!(json.contains("turnos_recentes"));
        assert!(json.contains("limite_tokens"));
    }

    #[test]
    fn versao_desconhecida_falha() {
        let json = r#"{
            "versao": 99,
            "mensagens": [],
            "contexto_fixo": [],
            "resumo_acumulado": null,
            "turnos_recentes": [],
            "orcamento": {
                "limite_tokens": 100,
                "reserva_resposta": 10,
                "limiar_compactacao_pct": 80,
                "manter_ultimos_turnos": 6,
                "limite_chars_ferramenta": 1200
            }
        }"#;
        let erro = SessaoCompactada::de_json(json).unwrap_err();
        assert!(matches!(erro, ErroContexto::SessaoInvalida(_)));
    }
}
