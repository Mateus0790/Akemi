//! Registro durável de ações e fila de confirmações pendentes da Akemi.
//!
//! O log de auditoria e a fila vivem no mesmo SQLite (WAL). Dado sensível é
//! mascarado antes de gravar. Pedido com [`Trust::Public`] nunca entra na fila
//! e nunca aprova nada.
//!
//! ```
//! use akemi_registro::{Decisao, NivelAcao, NovoRegistro, Registro, Trust};
//!
//! let registro = Registro::em_memoria().unwrap();
//! registro
//!     .registrar(NovoRegistro {
//!         acao: "hora".into(),
//!         parametros_json: "{}".into(),
//!         origem: Trust::Owner,
//!         nivel: NivelAcao::Free,
//!         decisao: Decisao::Executada,
//!         ator: Some("dono".into()),
//!         motivo: None,
//!         resultado_resumo: Some("15:04".into()),
//!         criado_em: None,
//!     })
//!     .unwrap();
//! ```

mod auditoria;
mod banco;
mod erro;
mod fila;
pub mod redacao;
mod tipos;

use std::path::Path;
use std::sync::Mutex;

use chrono::{DateTime, Utc};
use rusqlite::Connection;

pub use crate::erro::ErroRegistro;
pub use crate::tipos::{
    ConfirmacaoPendente, Decisao, EstadoConfirmacao, FiltroRegistros, NivelAcao, NovoPedido, NovoRegistro,
    RegistroAcao, Trust,
};

/// Handle do SQLite. Uma instância por arquivo (ou memória, nos testes).
pub struct Registro {
    conn: Mutex<Connection>,
}

impl Registro {
    /// Abre (ou cria) o banco no caminho dado, com WAL e schema automático.
    pub fn abrir(caminho: impl AsRef<Path>) -> Result<Self, ErroRegistro> {
        Ok(Self {
            conn: Mutex::new(banco::abrir_arquivo(caminho.as_ref())?),
        })
    }

    /// Banco em memória, para testes. Some quando o handle fecha.
    pub fn em_memoria() -> Result<Self, ErroRegistro> {
        Ok(Self {
            conn: Mutex::new(banco::abrir_memoria()?),
        })
    }

    fn com_conn<T>(&self, f: impl FnOnce(&Connection) -> Result<T, ErroRegistro>) -> Result<T, ErroRegistro> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| ErroRegistro::Interno("conexão SQLite envenenada".into()))?;
        f(&conn)
    }

    fn com_tx<T>(
        &self,
        f: impl FnOnce(&rusqlite::Transaction<'_>) -> Result<T, ErroRegistro>,
    ) -> Result<T, ErroRegistro> {
        let mut conn = self
            .conn
            .lock()
            .map_err(|_| ErroRegistro::Interno("conexão SQLite envenenada".into()))?;
        let tx = conn.transaction()?;
        let valor = f(&tx)?;
        tx.commit()?;
        Ok(valor)
    }

    /// Grava um registro no log, depois de redigir dado sensível.
    pub fn registrar(&self, novo: NovoRegistro) -> Result<RegistroAcao, ErroRegistro> {
        self.com_conn(|conn| auditoria::inserir(conn, novo))
    }

    /// Lista registros recentes, do mais novo para o mais antigo.
    pub fn listar(&self, filtro: &FiltroRegistros) -> Result<Vec<RegistroAcao>, ErroRegistro> {
        self.com_conn(|conn| auditoria::listar(conn, filtro))
    }

    /// Exporta o recorte filtrado em JSONL (um objeto por linha).
    pub fn exportar_jsonl(&self, filtro: &FiltroRegistros) -> Result<String, ErroRegistro> {
        self.com_conn(|conn| auditoria::exportar_jsonl(conn, filtro))
    }

    /// Coloca um pedido na fila. `Trust::Public` é bloqueado e auditado.
    pub fn enfileirar(&self, pedido: NovoPedido) -> Result<ConfirmacaoPendente, ErroRegistro> {
        if pedido.origem.e_publica() {
            self.com_tx(|tx| fila::bloquear_publico(tx, &pedido))?;
            return Err(ErroRegistro::OrigemPublicaBloqueada);
        }
        self.com_tx(|tx| fila::enfileirar(tx, pedido))
    }

    /// Lista o que ainda espera o dono. Itens vencidos viram expirados.
    pub fn listar_pendentes(&self, agora: DateTime<Utc>) -> Result<Vec<ConfirmacaoPendente>, ErroRegistro> {
        self.com_tx(|tx| {
            fila::expirar_vencidas(tx, agora)?;
            fila::listar_pendentes(tx)
        })
    }

    /// Aprova um item. Só [`Trust::Owner`]; expirado ou já decidido falha.
    pub fn aprovar(
        &self,
        id: &str,
        origem_aprovador: Trust,
        agora: DateTime<Utc>,
    ) -> Result<ConfirmacaoPendente, ErroRegistro> {
        if origem_aprovador.e_publica() {
            self.com_tx(|tx| fila::bloquear_aprovacao_publica(tx, id, agora))?;
            return Err(ErroRegistro::OrigemPublicaBloqueada);
        }
        if !origem_aprovador.e_dono() {
            return Err(ErroRegistro::AprovadorNaoAutorizado);
        }
        // A expiração precisa persistir mesmo quando a decisão falha.
        self.com_tx(|tx| fila::expirar_vencidas(tx, agora))?;
        self.com_tx(|tx| fila::aprovar(tx, id, origem_aprovador, agora))
    }

    /// Recusa um item. Só [`Trust::Owner`].
    pub fn recusar(
        &self,
        id: &str,
        origem_aprovador: Trust,
        motivo: Option<&str>,
        agora: DateTime<Utc>,
    ) -> Result<ConfirmacaoPendente, ErroRegistro> {
        if origem_aprovador.e_publica() {
            self.com_tx(|tx| fila::bloquear_aprovacao_publica(tx, id, agora))?;
            return Err(ErroRegistro::OrigemPublicaBloqueada);
        }
        if !origem_aprovador.e_dono() {
            return Err(ErroRegistro::AprovadorNaoAutorizado);
        }
        self.com_tx(|tx| fila::expirar_vencidas(tx, agora))?;
        self.com_tx(|tx| fila::recusar(tx, id, origem_aprovador, motivo, agora))
    }

    /// Marca como expirados os pendentes cujo `expira_em` já passou.
    pub fn expirar_vencidas(&self, agora: DateTime<Utc>) -> Result<usize, ErroRegistro> {
        self.com_tx(|tx| fila::expirar_vencidas(tx, agora))
    }
}
