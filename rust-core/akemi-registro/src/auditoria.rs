//! Persistência e consulta do log de auditoria.

use chrono::Utc;
use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::erro::ErroRegistro;
use crate::redacao::{redigir_json, redigir_opcional};
use crate::tipos::{instante_rfc3339, Decisao, FiltroRegistros, NivelAcao, NovoRegistro, RegistroAcao, Trust};

const LIMITE_PADRAO: u32 = 100;

pub fn inserir(conn: &Connection, novo: NovoRegistro) -> Result<RegistroAcao, ErroRegistro> {
    let registro = RegistroAcao {
        id: Uuid::new_v4().to_string(),
        criado_em: instante_rfc3339(novo.criado_em.unwrap_or_else(Utc::now)),
        acao: novo.acao,
        parametros_json: redigir_json(&novo.parametros_json)?,
        origem: novo.origem,
        nivel: novo.nivel,
        decisao: novo.decisao,
        ator: novo.ator,
        motivo: redigir_opcional(novo.motivo.as_deref()),
        resultado_resumo: redigir_opcional(novo.resultado_resumo.as_deref()),
    };
    gravar(conn, &registro)?;
    Ok(registro)
}

pub fn gravar(conn: &Connection, registro: &RegistroAcao) -> Result<(), ErroRegistro> {
    conn.execute(
        "INSERT INTO registros (
            id, criado_em, acao, parametros_json, origem, nivel, decisao, ator, motivo, resultado_resumo
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            registro.id,
            registro.criado_em,
            registro.acao,
            registro.parametros_json,
            registro.origem.as_str(),
            registro.nivel.as_str(),
            registro.decisao.as_str(),
            registro.ator,
            registro.motivo,
            registro.resultado_resumo,
        ],
    )?;
    Ok(())
}

pub fn listar(conn: &Connection, filtro: &FiltroRegistros) -> Result<Vec<RegistroAcao>, ErroRegistro> {
    let limite = filtro.limite.unwrap_or(LIMITE_PADRAO);
    let offset = filtro.offset.unwrap_or(0);
    let mut sql = String::from(
        "SELECT id, criado_em, acao, parametros_json, origem, nivel, decisao, ator, motivo, resultado_resumo
         FROM registros WHERE 1=1",
    );
    let mut valores: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();
    if let Some(origem) = filtro.origem {
        sql.push_str(" AND origem = ?");
        valores.push(Box::new(origem.as_str().to_string()));
    }
    if let Some(decisao) = filtro.decisao {
        sql.push_str(" AND decisao = ?");
        valores.push(Box::new(decisao.as_str().to_string()));
    }
    if let Some(acao) = &filtro.acao {
        sql.push_str(" AND acao = ?");
        valores.push(Box::new(acao.clone()));
    }
    sql.push_str(" ORDER BY criado_em DESC, id DESC LIMIT ? OFFSET ?");
    valores.push(Box::new(limite as i64));
    valores.push(Box::new(offset as i64));

    let mut stmt = conn.prepare(&sql)?;
    let params_ref: Vec<&dyn rusqlite::types::ToSql> = valores.iter().map(|v| v.as_ref()).collect();
    let linhas = stmt.query_map(params_ref.as_slice(), ler_registro)?;
    let mut saida = Vec::new();
    for linha in linhas {
        saida.push(linha??);
    }
    Ok(saida)
}

pub fn exportar_jsonl(conn: &Connection, filtro: &FiltroRegistros) -> Result<String, ErroRegistro> {
    let mut filtro_export = filtro.clone();
    if filtro_export.limite.is_none() {
        filtro_export.limite = Some(u32::MAX);
    }
    let registros = listar(conn, &filtro_export)?;
    let mut saida = String::new();
    for registro in registros {
        saida.push_str(&serde_json::to_string(&registro)?);
        saida.push('\n');
    }
    Ok(saida)
}

fn ler_registro(row: &rusqlite::Row<'_>) -> rusqlite::Result<Result<RegistroAcao, ErroRegistro>> {
    let origem: String = row.get(4)?;
    let nivel: String = row.get(5)?;
    let decisao: String = row.get(6)?;
    Ok((|| {
        Ok(RegistroAcao {
            id: row.get(0)?,
            criado_em: row.get(1)?,
            acao: row.get(2)?,
            parametros_json: row.get(3)?,
            origem: Trust::parse(&origem)?,
            nivel: NivelAcao::parse(&nivel)?,
            decisao: Decisao::parse(&decisao)?,
            ator: row.get(7)?,
            motivo: row.get(8)?,
            resultado_resumo: row.get(9)?,
        })
    })())
}
