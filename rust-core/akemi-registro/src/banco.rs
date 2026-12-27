//! Abre o SQLite, liga WAL e cria schema e índices.

use std::path::Path;

use rusqlite::Connection;

use crate::erro::ErroRegistro;

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS registros (
    id TEXT PRIMARY KEY,
    criado_em TEXT NOT NULL,
    acao TEXT NOT NULL,
    parametros_json TEXT NOT NULL,
    origem TEXT NOT NULL,
    nivel TEXT NOT NULL,
    decisao TEXT NOT NULL,
    ator TEXT,
    motivo TEXT,
    resultado_resumo TEXT
);
CREATE INDEX IF NOT EXISTS idx_registros_criado ON registros(criado_em DESC);
CREATE INDEX IF NOT EXISTS idx_registros_origem ON registros(origem);
CREATE INDEX IF NOT EXISTS idx_registros_decisao ON registros(decisao);
CREATE INDEX IF NOT EXISTS idx_registros_acao ON registros(acao);

CREATE TABLE IF NOT EXISTS confirmacoes (
    id TEXT PRIMARY KEY,
    acao TEXT NOT NULL,
    resumo_humano TEXT NOT NULL,
    parametros_json TEXT NOT NULL,
    origem TEXT NOT NULL,
    criado_em TEXT NOT NULL,
    expira_em TEXT NOT NULL,
    estado TEXT NOT NULL,
    decidido_em TEXT,
    motivo TEXT
);
CREATE INDEX IF NOT EXISTS idx_confirmacoes_estado ON confirmacoes(estado);
CREATE INDEX IF NOT EXISTS idx_confirmacoes_expira ON confirmacoes(expira_em);
CREATE INDEX IF NOT EXISTS idx_confirmacoes_criado ON confirmacoes(criado_em);
"#;

pub fn abrir_arquivo(caminho: &Path) -> Result<Connection, ErroRegistro> {
    if let Some(pai) = caminho.parent() {
        if !pai.as_os_str().is_empty() {
            std::fs::create_dir_all(pai).map_err(|e| ErroRegistro::Interno(e.to_string()))?;
        }
    }
    let conn = Connection::open(caminho)?;
    preparar(&conn)?;
    Ok(conn)
}

pub fn abrir_memoria() -> Result<Connection, ErroRegistro> {
    let conn = Connection::open_in_memory()?;
    preparar(&conn)?;
    Ok(conn)
}

fn preparar(conn: &Connection) -> Result<(), ErroRegistro> {
    conn.busy_timeout(std::time::Duration::from_secs(5))?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    let _modo: String = conn.query_row("PRAGMA journal_mode=WAL", [], |row| row.get(0))?;
    conn.execute_batch(SCHEMA)?;
    Ok(())
}
