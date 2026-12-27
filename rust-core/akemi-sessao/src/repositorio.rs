//! Persistência append-only das sessões e dos envelopes.

use rusqlite::{params, Connection, OptionalExtension, Transaction, TransactionBehavior};
use uuid::Uuid;

use crate::erro::ErroSessao;
use crate::projecao::projetar;
use crate::tipos::{
    agora_ms, argumentos_json_ok, exigir_texto, i64_para_seq, seq_para_i64, EnvelopeEvento, EstadoSessao, EventoSessao,
    NovaSessao, SessaoResumo, StatusSessao,
};

const LIMITE_PADRAO: u32 = 100;

pub fn criar_sessao(conn: &mut Connection, novo: NovaSessao) -> Result<SessaoResumo, ErroSessao> {
    exigir_texto(&novo.titulo, "titulo")?;
    exigir_texto(&novo.modelo, "modelo")?;
    exigir_texto(&novo.corpo_origem, "corpo_origem")?;
    let timestamp_ms = match novo.timestamp_ms {
        Some(valor) => valor,
        None => agora_ms()?,
    };
    let id = Uuid::new_v4().to_string();
    let evento = EventoSessao::SessaoCriada {
        titulo: novo.titulo.clone(),
        modelo: novo.modelo.clone(),
        parent_sessao_id: None,
        fork_seq: None,
    };
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    inserir_sessao(
        &tx,
        &SessaoResumo {
            id: id.clone(),
            titulo: novo.titulo,
            modelo: novo.modelo,
            parent_sessao_id: None,
            fork_seq: None,
            status: StatusSessao::Ativa,
            ultimo_seq: 1,
            criado_em_ms: timestamp_ms,
            atualizado_em_ms: timestamp_ms,
        },
    )?;
    gravar_envelope(
        &tx,
        &EnvelopeEvento {
            seq: 1,
            sessao_id: id.clone(),
            timestamp_ms,
            corpo_origem: novo.corpo_origem,
            tipo: evento,
        },
    )?;
    tx.commit()?;
    ler_resumo(conn, &id)
}

pub fn registrar_evento(
    conn: &mut Connection,
    sessao_id: &str,
    corpo_origem: &str,
    tipo: EventoSessao,
    timestamp_ms: Option<i64>,
) -> Result<EnvelopeEvento, ErroSessao> {
    exigir_texto(sessao_id, "sessao_id")?;
    exigir_texto(corpo_origem, "corpo_origem")?;
    validar_payload(&tipo)?;
    if matches!(tipo, EventoSessao::SessaoCriada { .. }) {
        return Err(ErroSessao::EventoInvalido(
            "SessaoCriada só entra por criar_sessao ou ramificar_sessao".into(),
        ));
    }
    let timestamp_ms = match timestamp_ms {
        Some(valor) => valor,
        None => agora_ms()?,
    };

    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let resumo = ler_resumo(&tx, sessao_id)?;
    if resumo.status == StatusSessao::Arquivada {
        return Err(ErroSessao::SessaoArquivada(sessao_id.to_string()));
    }
    validar_transicao(resumo.status, &tipo)?;

    let eventos = listar_todos(&tx, sessao_id)?;
    validar_contra_estado(&eventos, &tipo, resumo.ultimo_seq)?;

    let seq = resumo
        .ultimo_seq
        .checked_add(1)
        .ok_or_else(|| ErroSessao::SeqInvalido("seq estourou u64".into()))?;
    let status = status_apos_evento(resumo.status, &tipo);
    let envelope = EnvelopeEvento {
        seq,
        sessao_id: sessao_id.to_string(),
        timestamp_ms,
        corpo_origem: corpo_origem.to_string(),
        tipo,
    };
    gravar_envelope(&tx, &envelope)?;
    // O relógio do corpo pode vir atrasado; a ordem da lista não anda para trás.
    let atualizado_em_ms = resumo.atualizado_em_ms.max(timestamp_ms);
    atualizar_resumo(&tx, sessao_id, status, seq, atualizado_em_ms)?;
    tx.commit()?;
    Ok(envelope)
}

pub fn listar_eventos_apos(
    conn: &Connection,
    sessao_id: &str,
    cursor_seq: u64,
    limite: u32,
) -> Result<Vec<EnvelopeEvento>, ErroSessao> {
    exigir_texto(sessao_id, "sessao_id")?;
    let _ = ler_resumo(conn, sessao_id)?;
    let limite = if limite == 0 { LIMITE_PADRAO } else { limite };
    let mut stmt = conn.prepare(
        "SELECT seq, sessao_id, timestamp_ms, corpo_origem, payload_json
         FROM eventos
         WHERE sessao_id = ?1 AND seq > ?2
         ORDER BY seq ASC
         LIMIT ?3",
    )?;
    let linhas = stmt.query_map(
        params![sessao_id, seq_para_i64(cursor_seq)?, i64::from(limite)],
        ler_envelope,
    )?;
    coletar_envelopes(linhas)
}

pub fn listar_sessoes(conn: &Connection, incluir_arquivadas: bool) -> Result<Vec<SessaoResumo>, ErroSessao> {
    let sql = if incluir_arquivadas {
        "SELECT id, titulo, modelo, parent_sessao_id, fork_seq, status, ultimo_seq, criado_em_ms, atualizado_em_ms
         FROM sessoes
         ORDER BY atualizado_em_ms DESC, id DESC"
    } else {
        "SELECT id, titulo, modelo, parent_sessao_id, fork_seq, status, ultimo_seq, criado_em_ms, atualizado_em_ms
         FROM sessoes
         WHERE status != 'Arquivada'
         ORDER BY atualizado_em_ms DESC, id DESC"
    };
    let mut stmt = conn.prepare(sql)?;
    let linhas = stmt.query_map([], ler_resumo_row)?;
    let mut saida = Vec::new();
    for linha in linhas {
        saida.push(linha??);
    }
    Ok(saida)
}

pub fn ramificar_sessao(
    conn: &mut Connection,
    sessao_origem: &str,
    ate_seq: u64,
    novo_titulo: &str,
    corpo_origem: &str,
    timestamp_ms: Option<i64>,
) -> Result<SessaoResumo, ErroSessao> {
    exigir_texto(sessao_origem, "sessao_origem")?;
    exigir_texto(novo_titulo, "novo_titulo")?;
    exigir_texto(corpo_origem, "corpo_origem")?;
    if ate_seq == 0 {
        return Err(ErroSessao::SeqInvalido("ramificação exige ate_seq >= 1".into()));
    }
    let timestamp_ms = match timestamp_ms {
        Some(valor) => valor,
        None => agora_ms()?,
    };

    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let origem = ler_resumo(&tx, sessao_origem)?;
    if ate_seq > origem.ultimo_seq {
        return Err(ErroSessao::SeqInvalido(format!(
            "ate_seq {ate_seq} passa do último seq {}",
            origem.ultimo_seq
        )));
    }

    let eventos_origem = listar_todos(&tx, sessao_origem)?;
    let prefixo: Vec<EnvelopeEvento> = eventos_origem.into_iter().filter(|e| e.seq <= ate_seq).collect();
    let tamanho = u64::try_from(prefixo.len()).map_err(|_| ErroSessao::Interno("prefixo grande demais".into()))?;
    if tamanho != ate_seq {
        return Err(ErroSessao::SeqInvalido(format!("prefixo incompleto até seq {ate_seq}")));
    }

    let novo_id = Uuid::new_v4().to_string();
    let criada = EventoSessao::SessaoCriada {
        titulo: novo_titulo.to_string(),
        modelo: origem.modelo.clone(),
        parent_sessao_id: Some(sessao_origem.to_string()),
        fork_seq: Some(ate_seq),
    };

    inserir_sessao(
        &tx,
        &SessaoResumo {
            id: novo_id.clone(),
            titulo: novo_titulo.to_string(),
            modelo: origem.modelo.clone(),
            parent_sessao_id: Some(sessao_origem.to_string()),
            fork_seq: Some(ate_seq),
            status: StatusSessao::Ativa,
            ultimo_seq: ate_seq,
            criado_em_ms: timestamp_ms,
            atualizado_em_ms: timestamp_ms,
        },
    )?;

    gravar_envelope(
        &tx,
        &EnvelopeEvento {
            seq: 1,
            sessao_id: novo_id.clone(),
            timestamp_ms,
            corpo_origem: corpo_origem.to_string(),
            tipo: criada,
        },
    )?;

    for original in prefixo.iter().filter(|e| e.seq > 1) {
        // Arquivo é terminal na origem; o ramo precisa nascer gravável.
        if matches!(original.tipo, EventoSessao::SessaoArquivada) {
            continue;
        }
        gravar_envelope(
            &tx,
            &EnvelopeEvento {
                seq: original.seq,
                sessao_id: novo_id.clone(),
                timestamp_ms: original.timestamp_ms,
                corpo_origem: original.corpo_origem.clone(),
                tipo: original.tipo.clone(),
            },
        )?;
    }

    let eventos_fork = listar_todos(&tx, &novo_id)?;
    let estado = projetar(&eventos_fork)?;
    atualizar_resumo(&tx, &novo_id, estado.status, estado.ultimo_seq, timestamp_ms)?;
    tx.commit()?;
    ler_resumo(conn, &novo_id)
}

pub fn exportar_jsonl(conn: &Connection, sessao_id: &str) -> Result<String, ErroSessao> {
    exigir_texto(sessao_id, "sessao_id")?;
    let _ = ler_resumo(conn, sessao_id)?;
    let eventos = listar_todos(conn, sessao_id)?;
    let mut saida = String::new();
    for evento in eventos {
        saida.push_str(&serde_json::to_string(&evento)?);
        saida.push('\n');
    }
    Ok(saida)
}

pub fn projetar_sessao(conn: &Connection, sessao_id: &str) -> Result<EstadoSessao, ErroSessao> {
    exigir_texto(sessao_id, "sessao_id")?;
    let _ = ler_resumo(conn, sessao_id)?;
    projetar(&listar_todos(conn, sessao_id)?)
}

fn status_apos_evento(atual: StatusSessao, tipo: &EventoSessao) -> StatusSessao {
    match tipo {
        EventoSessao::SessaoPausada { .. } => StatusSessao::Pausada,
        EventoSessao::SessaoRetomada => StatusSessao::Ativa,
        EventoSessao::SessaoArquivada => StatusSessao::Arquivada,
        _ => atual,
    }
}

fn validar_payload(tipo: &EventoSessao) -> Result<(), ErroSessao> {
    match tipo {
        EventoSessao::SessaoCriada { titulo, modelo, .. } => {
            exigir_texto(titulo, "titulo")?;
            exigir_texto(modelo, "modelo")?;
        }
        EventoSessao::MensagemUsuario { id, .. } => exigir_texto(id, "id")?,
        EventoSessao::MensagemAssistente { id, modelo, .. } => {
            exigir_texto(id, "id")?;
            exigir_texto(modelo, "modelo")?;
        }
        EventoSessao::FerramentaSolicitada {
            call_id,
            ferramenta,
            argumentos_json,
        } => {
            exigir_texto(call_id, "call_id")?;
            exigir_texto(ferramenta, "ferramenta")?;
            argumentos_json_ok(argumentos_json)?;
        }
        EventoSessao::FerramentaConcluida {
            call_id, ferramenta, ..
        } => {
            exigir_texto(call_id, "call_id")?;
            exigir_texto(ferramenta, "ferramenta")?;
        }
        EventoSessao::SessaoCompactada { ate_seq, resumo } => {
            if *ate_seq == 0 {
                return Err(ErroSessao::SeqInvalido("compactação exige ate_seq >= 1".into()));
            }
            exigir_texto(resumo, "resumo")?;
        }
        EventoSessao::SessaoPausada { motivo } => exigir_texto(motivo, "motivo")?,
        EventoSessao::SessaoRetomada | EventoSessao::SessaoArquivada => {}
    }
    Ok(())
}

fn validar_transicao(status: StatusSessao, tipo: &EventoSessao) -> Result<(), ErroSessao> {
    let permitido = match status {
        StatusSessao::Arquivada => false,
        StatusSessao::Pausada => matches!(tipo, EventoSessao::SessaoRetomada | EventoSessao::SessaoArquivada),
        StatusSessao::Ativa => !matches!(tipo, EventoSessao::SessaoRetomada | EventoSessao::SessaoCriada { .. }),
    };
    if permitido {
        Ok(())
    } else {
        Err(ErroSessao::TransicaoInvalida {
            status: status.as_str().to_string(),
            evento: tipo.nome().to_string(),
        })
    }
}

fn validar_contra_estado(eventos: &[EnvelopeEvento], tipo: &EventoSessao, ultimo_seq: u64) -> Result<(), ErroSessao> {
    let estado = projetar(eventos)?;
    match tipo {
        EventoSessao::MensagemUsuario { id, .. } | EventoSessao::MensagemAssistente { id, .. } => {
            if eventos.iter().any(|e| mensagem_id(&e.tipo) == Some(id.as_str())) {
                return Err(ErroSessao::EventoInvalido(format!("id de mensagem repetido: {id}")));
            }
        }
        EventoSessao::FerramentaSolicitada { call_id, .. } => {
            if estado.ferramentas_pendentes.iter().any(|f| f.call_id == *call_id)
                || estado.ferramentas_concluidas.iter().any(|f| f.call_id == *call_id)
                || eventos.iter().any(|e| call_id_de(&e.tipo) == Some(call_id.as_str()))
            {
                return Err(ErroSessao::EventoInvalido(format!("call_id repetido: {call_id}")));
            }
        }
        EventoSessao::FerramentaConcluida {
            call_id, ferramenta, ..
        } => {
            let pendente = estado.ferramentas_pendentes.iter().find(|f| f.call_id == *call_id);
            match pendente {
                Some(pedido) if pedido.ferramenta == *ferramenta => {}
                Some(_) => {
                    return Err(ErroSessao::EventoInvalido(format!(
                        "ferramenta de {call_id} não bate com o pedido"
                    )));
                }
                None => {
                    return Err(ErroSessao::EventoInvalido(format!(
                        "não há ferramenta pendente {call_id}"
                    )));
                }
            }
        }
        EventoSessao::SessaoCompactada { ate_seq, .. } if *ate_seq > ultimo_seq => {
            return Err(ErroSessao::SeqInvalido(format!(
                "compactação ate_seq {ate_seq} passa do último seq {ultimo_seq}"
            )));
        }
        _ => {}
    }
    Ok(())
}

fn mensagem_id(tipo: &EventoSessao) -> Option<&str> {
    match tipo {
        EventoSessao::MensagemUsuario { id, .. } | EventoSessao::MensagemAssistente { id, .. } => Some(id),
        _ => None,
    }
}

fn call_id_de(tipo: &EventoSessao) -> Option<&str> {
    match tipo {
        EventoSessao::FerramentaSolicitada { call_id, .. } | EventoSessao::FerramentaConcluida { call_id, .. } => {
            Some(call_id)
        }
        _ => None,
    }
}

fn inserir_sessao(tx: &Transaction<'_>, resumo: &SessaoResumo) -> Result<(), ErroSessao> {
    tx.execute(
        "INSERT INTO sessoes (
            id, titulo, modelo, parent_sessao_id, fork_seq, status, ultimo_seq, criado_em_ms, atualizado_em_ms
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            resumo.id,
            resumo.titulo,
            resumo.modelo,
            resumo.parent_sessao_id,
            resumo.fork_seq.map(seq_para_i64).transpose()?,
            resumo.status.as_str(),
            seq_para_i64(resumo.ultimo_seq)?,
            resumo.criado_em_ms,
            resumo.atualizado_em_ms,
        ],
    )?;
    Ok(())
}

fn atualizar_resumo(
    tx: &Transaction<'_>,
    sessao_id: &str,
    status: StatusSessao,
    ultimo_seq: u64,
    atualizado_em_ms: i64,
) -> Result<(), ErroSessao> {
    tx.execute(
        "UPDATE sessoes SET status = ?1, ultimo_seq = ?2, atualizado_em_ms = ?3 WHERE id = ?4",
        params![status.as_str(), seq_para_i64(ultimo_seq)?, atualizado_em_ms, sessao_id],
    )?;
    Ok(())
}

fn gravar_envelope(tx: &Transaction<'_>, envelope: &EnvelopeEvento) -> Result<(), ErroSessao> {
    tx.execute(
        "INSERT INTO eventos (sessao_id, seq, timestamp_ms, corpo_origem, tipo, payload_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            envelope.sessao_id,
            seq_para_i64(envelope.seq)?,
            envelope.timestamp_ms,
            envelope.corpo_origem,
            envelope.tipo.nome(),
            serde_json::to_string(&envelope.tipo)?,
        ],
    )?;
    Ok(())
}

fn listar_todos(conn: &Connection, sessao_id: &str) -> Result<Vec<EnvelopeEvento>, ErroSessao> {
    let mut stmt = conn.prepare(
        "SELECT seq, sessao_id, timestamp_ms, corpo_origem, payload_json
         FROM eventos
         WHERE sessao_id = ?1
         ORDER BY seq ASC",
    )?;
    let linhas = stmt.query_map(params![sessao_id], ler_envelope)?;
    coletar_envelopes(linhas)
}

fn ler_resumo(conn: &Connection, sessao_id: &str) -> Result<SessaoResumo, ErroSessao> {
    conn.query_row(
        "SELECT id, titulo, modelo, parent_sessao_id, fork_seq, status, ultimo_seq, criado_em_ms, atualizado_em_ms
         FROM sessoes WHERE id = ?1",
        params![sessao_id],
        ler_resumo_row,
    )
    .optional()?
    .ok_or_else(|| ErroSessao::SessaoNaoEncontrada(sessao_id.to_string()))?
}

fn ler_resumo_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Result<SessaoResumo, ErroSessao>> {
    let status: String = row.get(5)?;
    let fork_seq: Option<i64> = row.get(4)?;
    let ultimo_seq: i64 = row.get(6)?;
    Ok((|| {
        Ok(SessaoResumo {
            id: row.get(0)?,
            titulo: row.get(1)?,
            modelo: row.get(2)?,
            parent_sessao_id: row.get(3)?,
            fork_seq: fork_seq.map(i64_para_seq).transpose()?,
            status: StatusSessao::parse(&status)?,
            ultimo_seq: i64_para_seq(ultimo_seq)?,
            criado_em_ms: row.get(7)?,
            atualizado_em_ms: row.get(8)?,
        })
    })())
}

fn ler_envelope(row: &rusqlite::Row<'_>) -> rusqlite::Result<Result<EnvelopeEvento, ErroSessao>> {
    let seq: i64 = row.get(0)?;
    let payload: String = row.get(4)?;
    Ok((|| {
        Ok(EnvelopeEvento {
            seq: i64_para_seq(seq)?,
            sessao_id: row.get(1)?,
            timestamp_ms: row.get(2)?,
            corpo_origem: row.get(3)?,
            tipo: serde_json::from_str(&payload)?,
        })
    })())
}

fn coletar_envelopes(
    linhas: rusqlite::MappedRows<
        '_,
        impl FnMut(&rusqlite::Row<'_>) -> rusqlite::Result<Result<EnvelopeEvento, ErroSessao>>,
    >,
) -> Result<Vec<EnvelopeEvento>, ErroSessao> {
    let mut saida = Vec::new();
    for linha in linhas {
        saida.push(linha??);
    }
    Ok(saida)
}
