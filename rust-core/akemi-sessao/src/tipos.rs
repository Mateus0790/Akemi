//! Tipos do protocolo de eventos e da projeção da sessão.

use serde::{Deserialize, Serialize};

use crate::erro::ErroSessao;

/// Status reconstruído da sessão.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StatusSessao {
    Ativa,
    Pausada,
    Arquivada,
}

impl StatusSessao {
    pub fn as_str(self) -> &'static str {
        match self {
            StatusSessao::Ativa => "Ativa",
            StatusSessao::Pausada => "Pausada",
            StatusSessao::Arquivada => "Arquivada",
        }
    }

    pub fn parse(valor: &str) -> Result<Self, ErroSessao> {
        match valor {
            "Ativa" => Ok(StatusSessao::Ativa),
            "Pausada" => Ok(StatusSessao::Pausada),
            "Arquivada" => Ok(StatusSessao::Arquivada),
            outro => Err(ErroSessao::ValorPersistidoInvalido(format!("status {outro}"))),
        }
    }
}

/// Papel de uma mensagem na lista ativa da projeção.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PapelMensagem {
    Usuario,
    Assistente,
    Resumo,
}

/// Evento de domínio da sessão. O envelope acrescenta `seq` e origem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo")]
pub enum EventoSessao {
    SessaoCriada {
        titulo: String,
        modelo: String,
        parent_sessao_id: Option<String>,
        fork_seq: Option<u64>,
    },
    MensagemUsuario {
        id: String,
        texto: String,
    },
    MensagemAssistente {
        id: String,
        texto: String,
        modelo: String,
    },
    FerramentaSolicitada {
        call_id: String,
        ferramenta: String,
        argumentos_json: String,
    },
    FerramentaConcluida {
        call_id: String,
        ferramenta: String,
        sucesso: bool,
        saida_resumida: String,
    },
    SessaoCompactada {
        ate_seq: u64,
        resumo: String,
    },
    SessaoPausada {
        motivo: String,
    },
    SessaoRetomada,
    SessaoArquivada,
}

impl EventoSessao {
    pub fn nome(&self) -> &'static str {
        match self {
            EventoSessao::SessaoCriada { .. } => "SessaoCriada",
            EventoSessao::MensagemUsuario { .. } => "MensagemUsuario",
            EventoSessao::MensagemAssistente { .. } => "MensagemAssistente",
            EventoSessao::FerramentaSolicitada { .. } => "FerramentaSolicitada",
            EventoSessao::FerramentaConcluida { .. } => "FerramentaConcluida",
            EventoSessao::SessaoCompactada { .. } => "SessaoCompactada",
            EventoSessao::SessaoPausada { .. } => "SessaoPausada",
            EventoSessao::SessaoRetomada => "SessaoRetomada",
            EventoSessao::SessaoArquivada => "SessaoArquivada",
        }
    }
}

/// Envelope persistido. `seq` é monotônico por sessão, começando em 1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnvelopeEvento {
    pub seq: u64,
    pub sessao_id: String,
    pub timestamp_ms: i64,
    pub corpo_origem: String,
    pub tipo: EventoSessao,
}

/// Pedido para abrir uma sessão nova (sem pai).
#[derive(Debug, Clone)]
pub struct NovaSessao {
    pub titulo: String,
    pub modelo: String,
    pub corpo_origem: String,
    pub timestamp_ms: Option<i64>,
}

/// Recorte da sessão para listagem. O estado completo sai de [`crate::projetar`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessaoResumo {
    pub id: String,
    pub titulo: String,
    pub modelo: String,
    pub parent_sessao_id: Option<String>,
    pub fork_seq: Option<u64>,
    pub status: StatusSessao,
    pub ultimo_seq: u64,
    pub criado_em_ms: i64,
    pub atualizado_em_ms: i64,
}

/// Mensagem visível depois da compactação mais recente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MensagemAtiva {
    pub id: String,
    pub seq: u64,
    pub papel: PapelMensagem,
    pub texto: String,
    pub modelo: Option<String>,
}

/// Chamada de ferramenta ainda sem `FerramentaConcluida`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FerramentaPendente {
    pub call_id: String,
    pub seq: u64,
    pub ferramenta: String,
    pub argumentos_json: String,
}

/// Chamada de ferramenta já encerrada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FerramentaEncerrada {
    pub call_id: String,
    pub seq_solicitada: Option<u64>,
    pub seq_concluida: u64,
    pub ferramenta: String,
    pub sucesso: bool,
    pub saida_resumida: String,
}

/// Estado atual reconstruído só a partir dos eventos, de forma determinística.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EstadoSessao {
    pub sessao_id: String,
    pub titulo: String,
    pub modelo: String,
    pub parent_sessao_id: Option<String>,
    pub fork_seq: Option<u64>,
    pub status: StatusSessao,
    pub ultimo_seq: u64,
    pub mensagens: Vec<MensagemAtiva>,
    pub ferramentas_pendentes: Vec<FerramentaPendente>,
    pub ferramentas_concluidas: Vec<FerramentaEncerrada>,
    pub contagem_turnos: u64,
    pub resumo_compactacao: Option<String>,
    pub compactada_ate_seq: Option<u64>,
    pub motivo_pausa: Option<String>,
}

pub fn exigir_texto(valor: &str, campo: &'static str) -> Result<(), ErroSessao> {
    if valor.trim().is_empty() {
        Err(ErroSessao::CampoVazio(campo))
    } else {
        Ok(())
    }
}

pub fn agora_ms() -> Result<i64, ErroSessao> {
    let duracao = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| ErroSessao::Interno(e.to_string()))?;
    i64::try_from(duracao.as_millis()).map_err(|_| ErroSessao::Interno("timestamp_ms estourou i64".into()))
}

pub fn seq_para_i64(seq: u64) -> Result<i64, ErroSessao> {
    i64::try_from(seq).map_err(|_| ErroSessao::SeqInvalido(format!("{seq} não cabe em INTEGER")))
}

pub fn i64_para_seq(valor: i64) -> Result<u64, ErroSessao> {
    u64::try_from(valor).map_err(|_| ErroSessao::ValorPersistidoInvalido(format!("seq {valor}")))
}

pub fn argumentos_json_ok(texto: &str) -> Result<(), ErroSessao> {
    serde_json::from_str::<serde_json::Value>(texto).map_err(|_| ErroSessao::ArgumentosInvalidos)?;
    Ok(())
}
