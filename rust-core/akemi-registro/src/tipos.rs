//! Tipos do registro de ações e da fila de confirmações.
//!
//! Os nomes batem com o núcleo: `Trust` (Owner / System / Public) e o nível
//! da ação (Free / Confirm / Forbidden).

use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};

use crate::erro::ErroRegistro;

/// De quem veio o pedido. Conteúdo público nunca executa nem confirma ação.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Trust {
    Owner,
    System,
    Public,
}

impl Trust {
    pub fn as_str(self) -> &'static str {
        match self {
            Trust::Owner => "Owner",
            Trust::System => "System",
            Trust::Public => "Public",
        }
    }

    pub fn parse(valor: &str) -> Result<Self, ErroRegistro> {
        match valor {
            "Owner" => Ok(Trust::Owner),
            "System" => Ok(Trust::System),
            "Public" => Ok(Trust::Public),
            outro => Err(ErroRegistro::ValorPersistidoInvalido(format!("origem {outro}"))),
        }
    }

    pub fn e_publica(self) -> bool {
        matches!(self, Trust::Public)
    }

    pub fn e_dono(self) -> bool {
        matches!(self, Trust::Owner)
    }
}

/// Nível de permissão da ação.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NivelAcao {
    Free,
    Confirm,
    Forbidden,
}

impl NivelAcao {
    pub fn as_str(self) -> &'static str {
        match self {
            NivelAcao::Free => "Free",
            NivelAcao::Confirm => "Confirm",
            NivelAcao::Forbidden => "Forbidden",
        }
    }

    pub fn parse(valor: &str) -> Result<Self, ErroRegistro> {
        match valor {
            "Free" => Ok(NivelAcao::Free),
            "Confirm" => Ok(NivelAcao::Confirm),
            "Forbidden" => Ok(NivelAcao::Forbidden),
            outro => Err(ErroRegistro::ValorPersistidoInvalido(format!("nivel {outro}"))),
        }
    }
}

/// O que aconteceu com o pedido.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Decisao {
    Executada,
    Confirmada,
    Negada,
    BloqueadaPorOrigem,
    Expirada,
    Erro,
}

impl Decisao {
    pub fn as_str(self) -> &'static str {
        match self {
            Decisao::Executada => "Executada",
            Decisao::Confirmada => "Confirmada",
            Decisao::Negada => "Negada",
            Decisao::BloqueadaPorOrigem => "BloqueadaPorOrigem",
            Decisao::Expirada => "Expirada",
            Decisao::Erro => "Erro",
        }
    }

    pub fn parse(valor: &str) -> Result<Self, ErroRegistro> {
        match valor {
            "Executada" => Ok(Decisao::Executada),
            "Confirmada" => Ok(Decisao::Confirmada),
            "Negada" => Ok(Decisao::Negada),
            "BloqueadaPorOrigem" => Ok(Decisao::BloqueadaPorOrigem),
            "Expirada" => Ok(Decisao::Expirada),
            "Erro" => Ok(Decisao::Erro),
            outro => Err(ErroRegistro::ValorPersistidoInvalido(format!("decisao {outro}"))),
        }
    }
}

/// Estado de um item da fila.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EstadoConfirmacao {
    Pendente,
    Aprovada,
    Recusada,
    Expirada,
}

impl EstadoConfirmacao {
    pub fn as_str(self) -> &'static str {
        match self {
            EstadoConfirmacao::Pendente => "Pendente",
            EstadoConfirmacao::Aprovada => "Aprovada",
            EstadoConfirmacao::Recusada => "Recusada",
            EstadoConfirmacao::Expirada => "Expirada",
        }
    }

    pub fn parse(valor: &str) -> Result<Self, ErroRegistro> {
        match valor {
            "Pendente" => Ok(EstadoConfirmacao::Pendente),
            "Aprovada" => Ok(EstadoConfirmacao::Aprovada),
            "Recusada" => Ok(EstadoConfirmacao::Recusada),
            "Expirada" => Ok(EstadoConfirmacao::Expirada),
            outro => Err(ErroRegistro::ValorPersistidoInvalido(format!("estado {outro}"))),
        }
    }
}

/// Um registro já gravado no log de auditoria.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegistroAcao {
    pub id: String,
    pub criado_em: String,
    pub acao: String,
    pub parametros_json: String,
    pub origem: Trust,
    pub nivel: NivelAcao,
    pub decisao: Decisao,
    pub ator: Option<String>,
    pub motivo: Option<String>,
    pub resultado_resumo: Option<String>,
}

/// Pedido para gravar um registro. `parametros_json`, `motivo` e
/// `resultado_resumo` são redigidos antes de persistir.
#[derive(Debug, Clone)]
pub struct NovoRegistro {
    pub acao: String,
    pub parametros_json: String,
    pub origem: Trust,
    pub nivel: NivelAcao,
    pub decisao: Decisao,
    pub ator: Option<String>,
    pub motivo: Option<String>,
    pub resultado_resumo: Option<String>,
    pub criado_em: Option<DateTime<Utc>>,
}

/// Filtros opcionais da consulta do log. Sem `limite`, devolve até 100 linhas.
#[derive(Debug, Clone, Default)]
pub struct FiltroRegistros {
    pub origem: Option<Trust>,
    pub decisao: Option<Decisao>,
    pub acao: Option<String>,
    pub limite: Option<u32>,
    pub offset: Option<u32>,
}

/// Pedido para entrar na fila de confirmações.
#[derive(Debug, Clone)]
pub struct NovoPedido {
    pub acao: String,
    pub resumo_humano: String,
    pub parametros_json: String,
    pub origem: Trust,
    pub criado_em: DateTime<Utc>,
    pub expira_em: DateTime<Utc>,
}

/// Item da fila de confirmações.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfirmacaoPendente {
    pub id: String,
    pub acao: String,
    pub resumo_humano: String,
    pub parametros_json: String,
    pub origem: Trust,
    pub criado_em: String,
    pub expira_em: String,
    pub estado: EstadoConfirmacao,
}

pub fn instante_rfc3339(agora: DateTime<Utc>) -> String {
    agora.to_rfc3339_opts(SecondsFormat::Millis, true)
}

pub fn parse_instante(texto: &str) -> Result<DateTime<Utc>, ErroRegistro> {
    DateTime::parse_from_rfc3339(texto)
        .map(|dt| dt.with_timezone(&Utc))
        .map_err(|_| ErroRegistro::InstanteInvalido(texto.to_string()))
}

pub fn parametros_ou_objeto(texto: &str) -> &str {
    if texto.trim().is_empty() {
        "{}"
    } else {
        texto
    }
}
