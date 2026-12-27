//! Abre o SQLite, liga WAL e cria schema e índices.

use std::path::Path;

use rusqlite::Connection;

use crate::erro::ErroSessao;

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS sessoes (
    id TEXT PRIMARY KEY,
    titulo TEXT NOT NULL,
    modelo TEXT NOT NULL,
    parent_sessao_id TEXT,
    fork_seq INTEGER,
    status TEXT NOT NULL,
    ultimo_seq INTEGER NOT NULL,
    criado_em_ms INTEGER NOT NULL,
    atualizado_em_ms INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_sessoes_status ON sessoes(status);
CREATE INDEX IF NOT EXISTS idx_sessoes_atualizado ON sessoes(atualizado_em_ms DESC);
CREATE INDEX IF NOT EXISTS idx_sessoes_parent ON sessoes(parent_sessao_id);

CREATE TABLE IF NOT EXISTS eventos (
    sessao_id TEXT NOT NULL,
    seq INTEGER NOT NULL,
    timestamp_ms INTEGER NOT NULL,
    corpo_origem TEXT NOT NULL,
    tipo TEXT NOT NULL,
    payload_json TEXT NOT NULL,
    PRIMARY KEY (sessao_id, seq),
    FOREIGN KEY (sessao_id) REFERENCES sessoes(id)
);
CREATE INDEX IF NOT EXISTS idx_eventos_sessao_seq ON eventos(sessao_id, seq);
CREATE INDEX IF NOT EXISTS idx_eventos_tipo ON eventos(tipo);
"#;

pub fn abrir_arquivo(caminho: &Path) -> Result<Connection, ErroSessao> {
    if let Some(pai) = caminho.parent() {
        if !pai.as_os_str().is_empty() {
            std::fs::create_dir_all(pai).map_err(|e| ErroSessao::Interno(e.to_string()))?;
        }
    }
    let conn = Connection::open(caminho)?;
    preparar(&conn)?;
    Ok(conn)
}

pub fn abrir_memoria() -> Result<Connection, ErroSessao> {
    let conn = Connection::open_in_memory()?;
    preparar(&conn)?;
    Ok(conn)
}

fn preparar(conn: &Connection) -> Result<(), ErroSessao> {
    conn.busy_timeout(std::time::Duration::from_secs(5))?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    let _modo: String = conn.query_row("PRAGMA journal_mode=WAL", [], |row| row.get(0))?;
    conn.execute_batch(SCHEMA)?;
    Ok(())
}
