//! Motor de sessões orientadas a eventos da Akemi.
//!
//! Cada conversa é um log append-only. Vários corpos (painel, celular, ESP32)
//! gravam envelopes com `seq` monotônico, sincronizam a partir de um cursor e
//! ramificam o histórico sem alterar a sessão de origem. [`projetar`] reconstrói
//! o estado de forma pura e determinística.
//!
//! ```
//! use akemi_sessao::{EventoSessao, NovaSessao, RepositorioSessao};
//!
//! let repo = RepositorioSessao::em_memoria().unwrap();
//! let sessao = repo
//!     .criar_sessao(NovaSessao {
//!         titulo: "Oi".into(),
//!         modelo: "akemi".into(),
//!         corpo_origem: "painel".into(),
//!         timestamp_ms: Some(1),
//!     })
//!     .unwrap();
//! repo.registrar_evento(
//!     &sessao.id,
//!     "celular",
//!     EventoSessao::MensagemUsuario {
//!         id: "m1".into(),
//!         texto: "oi".into(),
//!     },
//!     Some(2),
//! )
//! .unwrap();
//! ```

mod banco;
mod erro;
mod projecao;
mod repositorio;
mod tipos;

use std::path::Path;
use std::sync::Mutex;

use rusqlite::Connection;

pub use crate::erro::ErroSessao;
pub use crate::projecao::projetar;
pub use crate::tipos::{
    EnvelopeEvento, EstadoSessao, EventoSessao, FerramentaEncerrada, FerramentaPendente, MensagemAtiva, NovaSessao,
    PapelMensagem, SessaoResumo, StatusSessao,
};

/// Handle do SQLite. Uma instância por arquivo (ou memória, nos testes).
pub struct RepositorioSessao {
    conn: Mutex<Connection>,
}

impl RepositorioSessao {
    /// Abre (ou cria) o banco no caminho dado, com WAL e schema automático.
    pub fn abrir(caminho: impl AsRef<Path>) -> Result<Self, ErroSessao> {
        Ok(Self {
            conn: Mutex::new(banco::abrir_arquivo(caminho.as_ref())?),
        })
    }

    /// Banco em memória, para testes. Some quando o handle fecha.
    pub fn em_memoria() -> Result<Self, ErroSessao> {
        Ok(Self {
            conn: Mutex::new(banco::abrir_memoria()?),
        })
    }

    fn com_conn<T>(&self, f: impl FnOnce(&Connection) -> Result<T, ErroSessao>) -> Result<T, ErroSessao> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| ErroSessao::Interno("conexão SQLite envenenada".into()))?;
        f(&conn)
    }

    fn com_conn_mut<T>(&self, f: impl FnOnce(&mut Connection) -> Result<T, ErroSessao>) -> Result<T, ErroSessao> {
        let mut conn = self
            .conn
            .lock()
            .map_err(|_| ErroSessao::Interno("conexão SQLite envenenada".into()))?;
        f(&mut conn)
    }

    /// Cria a sessão e grava `SessaoCriada` como `seq` 1.
    pub fn criar_sessao(&self, novo: NovaSessao) -> Result<SessaoResumo, ErroSessao> {
        self.com_conn_mut(|conn| repositorio::criar_sessao(conn, novo))
    }

    /// Acrescenta um evento e atribui o próximo `seq` numa transação.
    pub fn registrar_evento(
        &self,
        sessao_id: &str,
        corpo_origem: &str,
        tipo: EventoSessao,
        timestamp_ms: Option<i64>,
    ) -> Result<EnvelopeEvento, ErroSessao> {
        self.com_conn_mut(|conn| repositorio::registrar_evento(conn, sessao_id, corpo_origem, tipo, timestamp_ms))
    }

    /// Eventos com `seq` maior que o cursor, para sincronizar outro corpo.
    pub fn listar_eventos_apos(
        &self,
        sessao_id: &str,
        cursor_seq: u64,
        limite: u32,
    ) -> Result<Vec<EnvelopeEvento>, ErroSessao> {
        self.com_conn(|conn| repositorio::listar_eventos_apos(conn, sessao_id, cursor_seq, limite))
    }

    /// Lista sessões. Sem `incluir_arquivadas`, omite as arquivadas.
    pub fn listar_sessoes(&self, incluir_arquivadas: bool) -> Result<Vec<SessaoResumo>, ErroSessao> {
        self.com_conn(|conn| repositorio::listar_sessoes(conn, incluir_arquivadas))
    }

    /// Cria um ramo com o prefixo até `ate_seq`. A origem permanece intacta.
    pub fn ramificar_sessao(
        &self,
        sessao_origem: &str,
        ate_seq: u64,
        novo_titulo: &str,
        corpo_origem: &str,
        timestamp_ms: Option<i64>,
    ) -> Result<SessaoResumo, ErroSessao> {
        self.com_conn_mut(|conn| {
            repositorio::ramificar_sessao(conn, sessao_origem, ate_seq, novo_titulo, corpo_origem, timestamp_ms)
        })
    }

    /// Exporta os envelopes da sessão em JSONL, um por linha, em ordem de `seq`.
    pub fn exportar_jsonl(&self, sessao_id: &str) -> Result<String, ErroSessao> {
        self.com_conn(|conn| repositorio::exportar_jsonl(conn, sessao_id))
    }

    /// Lê o log e devolve a projeção atual.
    pub fn projetar_sessao(&self, sessao_id: &str) -> Result<EstadoSessao, ErroSessao> {
        self.com_conn(|conn| repositorio::projetar_sessao(conn, sessao_id))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn serde_do_evento_usa_tag_tipo() {
        let evento = EventoSessao::MensagemUsuario {
            id: "m1".into(),
            texto: "oi".into(),
        };
        let json = serde_json::to_value(&evento).unwrap();
        assert_eq!(json["tipo"], "MensagemUsuario");
        assert_eq!(json["id"], "m1");
        let volta: EventoSessao = serde_json::from_value(json).unwrap();
        assert_eq!(volta, evento);
    }

    #[test]
    fn serde_de_variante_unitaria() {
        let json = serde_json::to_string(&EventoSessao::SessaoRetomada).unwrap();
        assert_eq!(json, r#"{"tipo":"SessaoRetomada"}"#);
        let arquivada = serde_json::to_string(&EventoSessao::SessaoArquivada).unwrap();
        assert_eq!(arquivada, r#"{"tipo":"SessaoArquivada"}"#);
    }
}
