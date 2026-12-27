//! Fila durável de confirmações. Vários pedidos convivem; um não sobrescreve o outro.

use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use uuid::Uuid;

use crate::auditoria;
use crate::erro::ErroRegistro;
use crate::redacao::{redigir_json, redigir_texto};
use crate::tipos::{
    instante_rfc3339, parse_instante, ConfirmacaoPendente, Decisao, EstadoConfirmacao, NivelAcao, NovoPedido,
    RegistroAcao, Trust,
};

pub fn enfileirar(conn: &Connection, pedido: NovoPedido) -> Result<ConfirmacaoPendente, ErroRegistro> {
    let item = ConfirmacaoPendente {
        id: Uuid::new_v4().to_string(),
        acao: pedido.acao,
        resumo_humano: redigir_texto(&pedido.resumo_humano),
        parametros_json: redigir_json(&pedido.parametros_json)?,
        origem: pedido.origem,
        criado_em: instante_rfc3339(pedido.criado_em),
        expira_em: instante_rfc3339(pedido.expira_em),
        estado: EstadoConfirmacao::Pendente,
    };
    conn.execute(
        "INSERT INTO confirmacoes (
            id, acao, resumo_humano, parametros_json, origem, criado_em, expira_em, estado
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            item.id,
            item.acao,
            item.resumo_humano,
            item.parametros_json,
            item.origem.as_str(),
            item.criado_em,
            item.expira_em,
            item.estado.as_str(),
        ],
    )?;
    Ok(item)
}

pub fn bloquear_publico(conn: &Connection, pedido: &NovoPedido) -> Result<(), ErroRegistro> {
    let parametros = redigir_json(&pedido.parametros_json).unwrap_or_else(|_| "{}".into());
    auditoria::gravar(
        conn,
        &RegistroAcao {
            id: Uuid::new_v4().to_string(),
            criado_em: instante_rfc3339(pedido.criado_em),
            acao: pedido.acao.clone(),
            parametros_json: parametros,
            origem: Trust::Public,
            nivel: NivelAcao::Confirm,
            decisao: Decisao::BloqueadaPorOrigem,
            ator: None,
            motivo: Some("origem pública não entra na fila".into()),
            resultado_resumo: Some(redigir_texto(&pedido.resumo_humano)),
        },
    )
}

pub fn bloquear_aprovacao_publica(conn: &Connection, id: &str, agora: DateTime<Utc>) -> Result<(), ErroRegistro> {
    let item = buscar(conn, id)?;
    let (acao, parametros, resumo) = match item {
        Some(c) => (c.acao, c.parametros_json, c.resumo_humano),
        None => (String::new(), "{}".into(), String::new()),
    };
    auditoria::gravar(
        conn,
        &RegistroAcao {
            id: Uuid::new_v4().to_string(),
            criado_em: instante_rfc3339(agora),
            acao,
            parametros_json: parametros,
            origem: Trust::Public,
            nivel: NivelAcao::Confirm,
            decisao: Decisao::BloqueadaPorOrigem,
            ator: None,
            motivo: Some("origem pública não aprova nem recusa".into()),
            resultado_resumo: Some(resumo),
        },
    )
}

pub fn listar_pendentes(conn: &Connection) -> Result<Vec<ConfirmacaoPendente>, ErroRegistro> {
    let mut stmt = conn.prepare(
        "SELECT id, acao, resumo_humano, parametros_json, origem, criado_em, expira_em, estado
         FROM confirmacoes WHERE estado = 'Pendente'
         ORDER BY criado_em ASC, id ASC",
    )?;
    let linhas = stmt.query_map([], ler_confirmacao)?;
    let mut saida = Vec::new();
    for linha in linhas {
        saida.push(linha??);
    }
    Ok(saida)
}

pub fn expirar_vencidas(conn: &Connection, agora: DateTime<Utc>) -> Result<usize, ErroRegistro> {
    let agora_txt = instante_rfc3339(agora);
    let mut stmt = conn.prepare(
        "SELECT id, acao, resumo_humano, parametros_json, origem, criado_em, expira_em, estado
         FROM confirmacoes WHERE estado = 'Pendente'",
    )?;
    let linhas = stmt.query_map([], ler_confirmacao)?;
    let mut vencidas = Vec::new();
    for linha in linhas {
        let item = linha??;
        if parse_instante(&item.expira_em)? <= agora {
            vencidas.push(item);
        }
    }
    drop(stmt);

    for item in &vencidas {
        conn.execute(
            "UPDATE confirmacoes SET estado = 'Expirada', decidido_em = ?1 WHERE id = ?2 AND estado = 'Pendente'",
            params![agora_txt, item.id],
        )?;
        auditoria::gravar(
            conn,
            &RegistroAcao {
                id: Uuid::new_v4().to_string(),
                criado_em: agora_txt.clone(),
                acao: item.acao.clone(),
                parametros_json: item.parametros_json.clone(),
                origem: item.origem,
                nivel: NivelAcao::Confirm,
                decisao: Decisao::Expirada,
                ator: None,
                motivo: Some("confirmação venceu".into()),
                resultado_resumo: Some(item.resumo_humano.clone()),
            },
        )?;
    }
    Ok(vencidas.len())
}

pub fn aprovar(
    conn: &Connection,
    id: &str,
    origem_aprovador: Trust,
    agora: DateTime<Utc>,
) -> Result<ConfirmacaoPendente, ErroRegistro> {
    decidir(
        conn,
        id,
        origem_aprovador,
        agora,
        EstadoConfirmacao::Aprovada,
        Decisao::Confirmada,
        None,
    )
}

pub fn recusar(
    conn: &Connection,
    id: &str,
    origem_aprovador: Trust,
    motivo: Option<&str>,
    agora: DateTime<Utc>,
) -> Result<ConfirmacaoPendente, ErroRegistro> {
    decidir(
        conn,
        id,
        origem_aprovador,
        agora,
        EstadoConfirmacao::Recusada,
        Decisao::Negada,
        motivo,
    )
}

fn decidir(
    conn: &Connection,
    id: &str,
    origem_aprovador: Trust,
    agora: DateTime<Utc>,
    estado: EstadoConfirmacao,
    decisao: Decisao,
    motivo: Option<&str>,
) -> Result<ConfirmacaoPendente, ErroRegistro> {
    expirar_vencidas(conn, agora)?;
    let mut item = buscar(conn, id)?.ok_or_else(|| ErroRegistro::ConfirmacaoNaoEncontrada(id.to_string()))?;
    match item.estado {
        EstadoConfirmacao::Pendente => {}
        EstadoConfirmacao::Expirada => return Err(ErroRegistro::ConfirmacaoExpirada(id.to_string())),
        EstadoConfirmacao::Aprovada | EstadoConfirmacao::Recusada => {
            return Err(ErroRegistro::ConfirmacaoJaDecidida(id.to_string()));
        }
    }
    if parse_instante(&item.expira_em)? <= agora {
        conn.execute(
            "UPDATE confirmacoes SET estado = 'Expirada', decidido_em = ?1 WHERE id = ?2",
            params![instante_rfc3339(agora), id],
        )?;
        return Err(ErroRegistro::ConfirmacaoExpirada(id.to_string()));
    }

    let agora_txt = instante_rfc3339(agora);
    let motivo_limpo = motivo.map(redigir_texto);
    conn.execute(
        "UPDATE confirmacoes SET estado = ?1, decidido_em = ?2, motivo = ?3 WHERE id = ?4 AND estado = 'Pendente'",
        params![estado.as_str(), agora_txt, motivo_limpo, id],
    )?;
    item.estado = estado;
    auditoria::gravar(
        conn,
        &RegistroAcao {
            id: Uuid::new_v4().to_string(),
            criado_em: agora_txt,
            acao: item.acao.clone(),
            parametros_json: item.parametros_json.clone(),
            origem: item.origem,
            nivel: NivelAcao::Confirm,
            decisao,
            ator: Some(origem_aprovador.as_str().to_string()),
            motivo: motivo_limpo.or_else(|| Some(format!("decidido por {}", origem_aprovador.as_str()))),
            resultado_resumo: Some(item.resumo_humano.clone()),
        },
    )?;
    Ok(item)
}

pub fn buscar(conn: &Connection, id: &str) -> Result<Option<ConfirmacaoPendente>, ErroRegistro> {
    let mut stmt = conn.prepare(
        "SELECT id, acao, resumo_humano, parametros_json, origem, criado_em, expira_em, estado
         FROM confirmacoes WHERE id = ?1",
    )?;
    stmt.query_row(params![id], ler_confirmacao).optional()?.transpose()
}

fn ler_confirmacao(row: &rusqlite::Row<'_>) -> rusqlite::Result<Result<ConfirmacaoPendente, ErroRegistro>> {
    let origem: String = row.get(4)?;
    let estado: String = row.get(7)?;
    Ok((|| {
        Ok(ConfirmacaoPendente {
            id: row.get(0)?,
            acao: row.get(1)?,
            resumo_humano: row.get(2)?,
            parametros_json: row.get(3)?,
            origem: Trust::parse(&origem)?,
            criado_em: row.get(5)?,
            expira_em: row.get(6)?,
            estado: EstadoConfirmacao::parse(&estado)?,
        })
    })())
}
