//! Projeção pura e determinística do log de eventos.

use crate::erro::ErroSessao;
use crate::tipos::{
    EnvelopeEvento, EstadoSessao, EventoSessao, FerramentaEncerrada, FerramentaPendente, MensagemAtiva, PapelMensagem,
    StatusSessao,
};

/// Reconstrói o estado atual a partir dos eventos, na ordem de `seq`.
///
/// A lista de mensagens ativas respeita a `SessaoCompactada` mais recente:
/// some o que tem `seq <= ate_seq` e entra o resumo no topo. Turnos contam
/// cada `MensagemUsuario` do histórico inteiro, inclusive o que foi compactado.
/// Chamadas de ferramenta pendentes e concluídas permanecem visíveis: a
/// compactação resume o diálogo, não apaga o estado das ferramentas.
pub fn projetar(eventos: &[EnvelopeEvento]) -> Result<EstadoSessao, ErroSessao> {
    if eventos.is_empty() {
        return Err(ErroSessao::EventoInvalido(
            "projeção exige ao menos SessaoCriada".into(),
        ));
    }

    let mut esperado = 1_u64;
    let sessao_id = eventos[0].sessao_id.clone();
    if sessao_id.trim().is_empty() {
        return Err(ErroSessao::CampoVazio("sessao_id"));
    }

    let mut estado: Option<EstadoSessao> = None;
    let mut mensagens_historico: Vec<MensagemAtiva> = Vec::new();
    let mut pendentes: Vec<FerramentaPendente> = Vec::new();
    let mut concluidas: Vec<FerramentaEncerrada> = Vec::new();
    let mut compactacao: Option<(u64, u64, String)> = None;

    for envelope in eventos {
        if envelope.sessao_id != sessao_id {
            return Err(ErroSessao::EventoInvalido(format!(
                "evento seq {} pertence a outra sessão",
                envelope.seq
            )));
        }
        if envelope.seq != esperado {
            return Err(ErroSessao::SeqInvalido(format!(
                "esperado {esperado}, veio {}",
                envelope.seq
            )));
        }
        esperado = esperado
            .checked_add(1)
            .ok_or_else(|| ErroSessao::SeqInvalido("seq estourou u64".into()))?;

        match &envelope.tipo {
            EventoSessao::SessaoCriada {
                titulo,
                modelo,
                parent_sessao_id,
                fork_seq,
            } => {
                if estado.is_some() {
                    return Err(ErroSessao::EventoInvalido(
                        "SessaoCriada só pode ser o primeiro evento".into(),
                    ));
                }
                if envelope.seq != 1 {
                    return Err(ErroSessao::EventoInvalido("SessaoCriada precisa ter seq 1".into()));
                }
                estado = Some(EstadoSessao {
                    sessao_id: sessao_id.clone(),
                    titulo: titulo.clone(),
                    modelo: modelo.clone(),
                    parent_sessao_id: parent_sessao_id.clone(),
                    fork_seq: *fork_seq,
                    status: StatusSessao::Ativa,
                    ultimo_seq: 1,
                    mensagens: Vec::new(),
                    ferramentas_pendentes: Vec::new(),
                    ferramentas_concluidas: Vec::new(),
                    contagem_turnos: 0,
                    resumo_compactacao: None,
                    compactada_ate_seq: None,
                    motivo_pausa: None,
                });
            }
            outro => {
                let atual = estado
                    .as_mut()
                    .ok_or_else(|| ErroSessao::EventoInvalido("o primeiro evento precisa ser SessaoCriada".into()))?;
                aplicar_evento(
                    atual,
                    envelope.seq,
                    outro,
                    &mut mensagens_historico,
                    &mut pendentes,
                    &mut concluidas,
                    &mut compactacao,
                )?;
                atual.ultimo_seq = envelope.seq;
            }
        }
    }

    let mut estado = estado.ok_or_else(|| ErroSessao::EventoInvalido("faltou SessaoCriada".into()))?;
    materializar_visao(&mut estado, &mensagens_historico, &pendentes, &concluidas, compactacao);
    Ok(estado)
}

fn aplicar_evento(
    estado: &mut EstadoSessao,
    seq: u64,
    evento: &EventoSessao,
    mensagens: &mut Vec<MensagemAtiva>,
    pendentes: &mut Vec<FerramentaPendente>,
    concluidas: &mut Vec<FerramentaEncerrada>,
    compactacao: &mut Option<(u64, u64, String)>,
) -> Result<(), ErroSessao> {
    match evento {
        EventoSessao::SessaoCriada { .. } => Err(ErroSessao::EventoInvalido(
            "SessaoCriada só pode ser o primeiro evento".into(),
        )),
        EventoSessao::MensagemUsuario { id, texto } => {
            estado.contagem_turnos = estado.contagem_turnos.saturating_add(1);
            mensagens.push(MensagemAtiva {
                id: id.clone(),
                seq,
                papel: PapelMensagem::Usuario,
                texto: texto.clone(),
                modelo: None,
            });
            Ok(())
        }
        EventoSessao::MensagemAssistente { id, texto, modelo } => {
            mensagens.push(MensagemAtiva {
                id: id.clone(),
                seq,
                papel: PapelMensagem::Assistente,
                texto: texto.clone(),
                modelo: Some(modelo.clone()),
            });
            Ok(())
        }
        EventoSessao::FerramentaSolicitada {
            call_id,
            ferramenta,
            argumentos_json,
        } => {
            pendentes.push(FerramentaPendente {
                call_id: call_id.clone(),
                seq,
                ferramenta: ferramenta.clone(),
                argumentos_json: argumentos_json.clone(),
            });
            Ok(())
        }
        EventoSessao::FerramentaConcluida {
            call_id,
            ferramenta,
            sucesso,
            saida_resumida,
        } => {
            let seq_solicitada = pendentes.iter().position(|p| p.call_id == *call_id).map(|i| {
                let pendente = pendentes.remove(i);
                pendente.seq
            });
            concluidas.push(FerramentaEncerrada {
                call_id: call_id.clone(),
                seq_solicitada,
                seq_concluida: seq,
                ferramenta: ferramenta.clone(),
                sucesso: *sucesso,
                saida_resumida: saida_resumida.clone(),
            });
            Ok(())
        }
        EventoSessao::SessaoCompactada { ate_seq, resumo } => {
            *compactacao = Some((seq, *ate_seq, resumo.clone()));
            Ok(())
        }
        EventoSessao::SessaoPausada { motivo } => {
            estado.status = StatusSessao::Pausada;
            estado.motivo_pausa = Some(motivo.clone());
            Ok(())
        }
        EventoSessao::SessaoRetomada => {
            estado.status = StatusSessao::Ativa;
            estado.motivo_pausa = None;
            Ok(())
        }
        EventoSessao::SessaoArquivada => {
            estado.status = StatusSessao::Arquivada;
            estado.motivo_pausa = None;
            Ok(())
        }
    }
}

fn materializar_visao(
    estado: &mut EstadoSessao,
    mensagens: &[MensagemAtiva],
    pendentes: &[FerramentaPendente],
    concluidas: &[FerramentaEncerrada],
    compactacao: Option<(u64, u64, String)>,
) {
    if let Some((seq_evento, ate_seq, resumo)) = compactacao {
        estado.compactada_ate_seq = Some(ate_seq);
        estado.resumo_compactacao = Some(resumo.clone());
        estado.mensagens = Vec::with_capacity(mensagens.len() + 1);
        estado.mensagens.push(MensagemAtiva {
            id: format!("resumo-{seq_evento}"),
            seq: seq_evento,
            papel: PapelMensagem::Resumo,
            texto: resumo,
            modelo: None,
        });
        estado
            .mensagens
            .extend(mensagens.iter().filter(|m| m.seq > ate_seq).cloned());
    } else {
        estado.mensagens = mensagens.to_vec();
    }
    estado.ferramentas_pendentes = pendentes.to_vec();
    estado.ferramentas_concluidas = concluidas.to_vec();
}

#[cfg(test)]
mod testes {
    use super::*;

    fn env(seq: u64, tipo: EventoSessao) -> EnvelopeEvento {
        EnvelopeEvento {
            seq,
            sessao_id: "s1".into(),
            timestamp_ms: 1_000 + seq as i64,
            corpo_origem: "painel".into(),
            tipo,
        }
    }

    fn criada() -> EnvelopeEvento {
        env(
            1,
            EventoSessao::SessaoCriada {
                titulo: "Oi".into(),
                modelo: "akemi".into(),
                parent_sessao_id: None,
                fork_seq: None,
            },
        )
    }

    #[test]
    fn projecao_vazia_falha() {
        let erro = projetar(&[]).unwrap_err();
        assert!(matches!(erro, ErroSessao::EventoInvalido(_)));
    }

    #[test]
    fn mensagens_e_turnos() {
        let eventos = vec![
            criada(),
            env(
                2,
                EventoSessao::MensagemUsuario {
                    id: "u1".into(),
                    texto: "oi".into(),
                },
            ),
            env(
                3,
                EventoSessao::MensagemAssistente {
                    id: "a1".into(),
                    texto: "olá".into(),
                    modelo: "akemi".into(),
                },
            ),
        ];
        let estado = projetar(&eventos).unwrap();
        assert_eq!(estado.status, StatusSessao::Ativa);
        assert_eq!(estado.ultimo_seq, 3);
        assert_eq!(estado.contagem_turnos, 1);
        assert_eq!(estado.mensagens.len(), 2);
        assert_eq!(estado.mensagens[0].papel, PapelMensagem::Usuario);
        assert_eq!(estado.mensagens[1].modelo.as_deref(), Some("akemi"));
    }

    #[test]
    fn compactacao_mais_recente_esconde_historico() {
        let eventos = vec![
            criada(),
            env(
                2,
                EventoSessao::MensagemUsuario {
                    id: "u1".into(),
                    texto: "um".into(),
                },
            ),
            env(
                3,
                EventoSessao::MensagemAssistente {
                    id: "a1".into(),
                    texto: "dois".into(),
                    modelo: "akemi".into(),
                },
            ),
            env(
                4,
                EventoSessao::SessaoCompactada {
                    ate_seq: 3,
                    resumo: "resumo antigo".into(),
                },
            ),
            env(
                5,
                EventoSessao::MensagemUsuario {
                    id: "u2".into(),
                    texto: "três".into(),
                },
            ),
            env(
                6,
                EventoSessao::SessaoCompactada {
                    ate_seq: 5,
                    resumo: "resumo novo".into(),
                },
            ),
            env(
                7,
                EventoSessao::MensagemAssistente {
                    id: "a2".into(),
                    texto: "quatro".into(),
                    modelo: "akemi".into(),
                },
            ),
        ];
        let estado = projetar(&eventos).unwrap();
        assert_eq!(estado.compactada_ate_seq, Some(5));
        assert_eq!(estado.resumo_compactacao.as_deref(), Some("resumo novo"));
        assert_eq!(estado.contagem_turnos, 2);
        assert_eq!(estado.mensagens.len(), 2);
        assert_eq!(estado.mensagens[0].papel, PapelMensagem::Resumo);
        assert_eq!(estado.mensagens[0].texto, "resumo novo");
        assert_eq!(estado.mensagens[1].id, "a2");
    }

    #[test]
    fn ferramentas_pendentes_e_concluidas() {
        let eventos = vec![
            criada(),
            env(
                2,
                EventoSessao::FerramentaSolicitada {
                    call_id: "c1".into(),
                    ferramenta: "hora".into(),
                    argumentos_json: "{}".into(),
                },
            ),
            env(
                3,
                EventoSessao::FerramentaSolicitada {
                    call_id: "c2".into(),
                    ferramenta: "clima".into(),
                    argumentos_json: r#"{"cidade":"Recife"}"#.into(),
                },
            ),
            env(
                4,
                EventoSessao::FerramentaConcluida {
                    call_id: "c1".into(),
                    ferramenta: "hora".into(),
                    sucesso: true,
                    saida_resumida: "12:00".into(),
                },
            ),
        ];
        let estado = projetar(&eventos).unwrap();
        assert_eq!(estado.ferramentas_pendentes.len(), 1);
        assert_eq!(estado.ferramentas_pendentes[0].call_id, "c2");
        assert_eq!(estado.ferramentas_concluidas.len(), 1);
        assert_eq!(estado.ferramentas_concluidas[0].call_id, "c1");
        assert_eq!(estado.ferramentas_concluidas[0].seq_solicitada, Some(2));
    }

    #[test]
    fn compactacao_nao_esconde_ferramentas() {
        let eventos = vec![
            criada(),
            env(
                2,
                EventoSessao::FerramentaSolicitada {
                    call_id: "c1".into(),
                    ferramenta: "hora".into(),
                    argumentos_json: "{}".into(),
                },
            ),
            env(
                3,
                EventoSessao::SessaoCompactada {
                    ate_seq: 2,
                    resumo: "pediu a hora".into(),
                },
            ),
        ];
        let estado = projetar(&eventos).unwrap();
        assert_eq!(estado.ferramentas_pendentes.len(), 1);
        assert_eq!(estado.ferramentas_pendentes[0].call_id, "c1");
        assert_eq!(estado.mensagens.len(), 1);
        assert_eq!(estado.mensagens[0].papel, PapelMensagem::Resumo);
    }

    #[test]
    fn pausa_retoma_e_arquiva() {
        let mut eventos = vec![
            criada(),
            env(
                2,
                EventoSessao::SessaoPausada {
                    motivo: "usuario".into(),
                },
            ),
        ];
        let pausada = projetar(&eventos).unwrap();
        assert_eq!(pausada.status, StatusSessao::Pausada);
        assert_eq!(pausada.motivo_pausa.as_deref(), Some("usuario"));

        eventos.push(env(3, EventoSessao::SessaoRetomada));
        let ativa = projetar(&eventos).unwrap();
        assert_eq!(ativa.status, StatusSessao::Ativa);
        assert!(ativa.motivo_pausa.is_none());

        eventos.push(env(4, EventoSessao::SessaoArquivada));
        let arquivada = projetar(&eventos).unwrap();
        assert_eq!(arquivada.status, StatusSessao::Arquivada);
        assert_eq!(arquivada.ultimo_seq, 4);
    }

    #[test]
    fn mesma_entrada_mesmo_estado() {
        let eventos = vec![
            criada(),
            env(
                2,
                EventoSessao::MensagemUsuario {
                    id: "u1".into(),
                    texto: "oi".into(),
                },
            ),
        ];
        assert_eq!(projetar(&eventos).unwrap(), projetar(&eventos).unwrap());
    }

    #[test]
    fn seq_fora_de_ordem_falha() {
        let eventos = vec![
            criada(),
            env(
                3,
                EventoSessao::MensagemUsuario {
                    id: "u1".into(),
                    texto: "oi".into(),
                },
            ),
        ];
        let erro = projetar(&eventos).unwrap_err();
        assert!(matches!(erro, ErroSessao::SeqInvalido(_)));
    }
}
