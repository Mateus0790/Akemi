//! Tipos do registro de ferramentas e da política de execução.
//!
//! `Trust` reexporta o modelo de `akemi-registro`. Na política, o nível
//! confiável (`Trusted` no desenho desta crate) é `Trust::System`: sensores,
//! timers e a própria Akemi, acima de `Public` e abaixo de `Owner`.

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub use akemi_registro::Trust;

use crate::erro::ErroFerramentas;

/// Risco da ferramenta. Sobe de leitura até ação de sistema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NivelRisco {
    Leitura,
    Escrita,
    Destrutiva,
    Sistema,
}

impl NivelRisco {
    pub fn as_str(self) -> &'static str {
        match self {
            NivelRisco::Leitura => "Leitura",
            NivelRisco::Escrita => "Escrita",
            NivelRisco::Destrutiva => "Destrutiva",
            NivelRisco::Sistema => "Sistema",
        }
    }

    pub fn parse(valor: &str) -> Result<Self, ErroFerramentas> {
        match valor {
            "Leitura" => Ok(NivelRisco::Leitura),
            "Escrita" => Ok(NivelRisco::Escrita),
            "Destrutiva" => Ok(NivelRisco::Destrutiva),
            "Sistema" => Ok(NivelRisco::Sistema),
            outro => Err(ErroFerramentas::SkillInvalida(format!("risco {outro}"))),
        }
    }

    pub fn e_leitura(self) -> bool {
        matches!(self, NivelRisco::Leitura)
    }

    pub fn e_escrita(self) -> bool {
        matches!(self, NivelRisco::Escrita)
    }

    pub fn e_destrutiva_ou_sistema(self) -> bool {
        matches!(self, NivelRisco::Destrutiva | NivelRisco::Sistema)
    }
}

/// Definição tipada de uma ferramenta que a Akemi pode chamar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DefinicaoFerramenta {
    pub nome: String,
    pub descricao: String,
    pub risco: NivelRisco,
    pub parametros_obrigatorios: Vec<String>,
    pub schema_json: Value,
    pub requer_confirmacao: bool,
    /// Vazio = qualquer corpo. Preenchido = só esses corpos.
    pub corpos_permitidos: Vec<String>,
}

impl DefinicaoFerramenta {
    /// Confere o slug e normaliza listas (ordem estável, sem duplicata).
    pub fn validar(mut self) -> Result<Self, ErroFerramentas> {
        validar_nome(&self.nome)?;
        self.parametros_obrigatorios = normalizar_lista(self.parametros_obrigatorios);
        self.corpos_permitidos = normalizar_lista(self.corpos_permitidos);
        if !self.schema_json.is_object() && !self.schema_json.is_null() {
            return Err(ErroFerramentas::SkillInvalida(
                "schema_json precisa ser objeto JSON".into(),
            ));
        }
        if self.schema_json.is_null() {
            self.schema_json = Value::Object(Default::default());
        }
        Ok(self)
    }

    /// `true` se o corpo pode pedir esta ferramenta.
    pub fn corpo_autorizado(&self, corpo: &str) -> bool {
        self.corpos_permitidos.is_empty() || self.corpos_permitidos.iter().any(|c| c == corpo)
    }
}

/// Resultado da política para um pedido `(ferramenta, origem, corpo)`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DecisaoExecucao {
    Permitir,
    ExigirConfirmacao { motivo: String },
    Negar { motivo: String },
}

impl DecisaoExecucao {
    pub fn e_permitir(&self) -> bool {
        matches!(self, DecisaoExecucao::Permitir)
    }

    pub fn e_negacao(&self) -> bool {
        matches!(self, DecisaoExecucao::Negar { .. })
    }
}

/// O que fazer com `Trust::System` em ferramenta destrutiva ou de sistema.
/// Nunca há auto-permissão: ou nega, ou exige confirmação.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum PoliticaTrustedAltoRisco {
    #[default]
    Negar,
    ExigirConfirmacao,
}

/// Skill Markdown já parseada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Skill {
    pub nome: String,
    pub descricao: String,
    pub tags: Vec<String>,
    pub tools: Vec<String>,
    pub corpo: String,
    pub caminho: String,
}

/// Um arquivo que o carregador recusou, sem abortar o diretório.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErroCargaSkill {
    pub caminho: String,
    pub motivo: String,
}

/// Resultado da leitura de um diretório de skills.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct RelatorioCarga {
    pub skills: Vec<Skill>,
    pub erros: Vec<ErroCargaSkill>,
}

/// Slug ASCII `[a-z0-9_-]+`.
pub fn validar_nome(nome: &str) -> Result<(), ErroFerramentas> {
    if nome_valido(nome) {
        Ok(())
    } else {
        Err(ErroFerramentas::NomeInvalido(nome.to_string()))
    }
}

pub fn nome_valido(nome: &str) -> bool {
    !nome.is_empty()
        && nome
            .bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-'))
}

fn normalizar_lista(mut itens: Vec<String>) -> Vec<String> {
    itens.retain(|s| !s.is_empty());
    itens.sort();
    itens.dedup();
    itens
}

/// Converte o `Trust` do registro. `System` é o nível confiável da política.
pub fn trust_confiavel() -> Trust {
    Trust::System
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn slug_aceita_ascii_e_recusa_o_resto() {
        assert!(nome_valido("hora"));
        assert!(nome_valido("abrir_programa"));
        assert!(nome_valido("mcp-arquivos"));
        assert!(nome_valido("a1"));
        assert!(!nome_valido(""));
        assert!(!nome_valido("Hora"));
        assert!(!nome_valido("abrir programa"));
        assert!(!nome_valido("ação"));
        assert!(!nome_valido("tool.name"));
        assert!(!nome_valido("../x"));
    }

    #[test]
    fn system_e_o_nivel_confiavel() {
        assert_eq!(trust_confiavel(), Trust::System);
        assert!(!Trust::System.e_publica());
        assert!(!Trust::System.e_dono());
    }
}
