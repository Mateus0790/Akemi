//! Testes de integração do repositório de sessões.

use std::fs;
use std::path::PathBuf;

use akemi_sessao::{projetar, ErroSessao, EventoSessao, NovaSessao, PapelMensagem, RepositorioSessao, StatusSessao};
use uuid::Uuid;

fn pasta_temp() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("akemi-sessao-{}", Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn nova(titulo: &str, corpo: &str, ts: i64) -> NovaSessao {
    NovaSessao {
        titulo: titulo.into(),
        modelo: "akemi".into(),
        corpo_origem: corpo.into(),
        timestamp_ms: Some(ts),
    }
}

fn usuario(id: &str, texto: &str) -> EventoSessao {
    EventoSessao::MensagemUsuario {
        id: id.into(),
        texto: texto.into(),
    }
}

fn assistente(id: &str, texto: &str) -> EventoSessao {
    EventoSessao::MensagemAssistente {
        id: id.into(),
        texto: texto.into(),
        modelo: "akemi".into(),
    }
}

#[test]
fn criar_grava_seq_1_e_lista() {
    let repo = RepositorioSessao::em_memoria().unwrap();
    let sessao = repo.criar_sessao(nova("Conversa", "painel", 10)).unwrap();
    assert_eq!(sessao.ultimo_seq, 1);
    assert_eq!(sessao.status, StatusSessao::Ativa);
    assert!(sessao.parent_sessao_id.is_none());

    let eventos = repo.listar_eventos_apos(&sessao.id, 0, 10).unwrap();
    assert_eq!(eventos.len(), 1);
    assert_eq!(eventos[0].seq, 1);
    assert_eq!(eventos[0].corpo_origem, "painel");
    match &eventos[0].tipo {
        EventoSessao::SessaoCriada { titulo, modelo, .. } => {
            assert_eq!(titulo, "Conversa");
            assert_eq!(modelo, "akemi");
        }
        outro => panic!("esperava SessaoCriada, veio {outro:?}"),
    }

    let lista = repo.listar_sessoes(false).unwrap();
    assert_eq!(lista.len(), 1);
    assert_eq!(lista[0].id, sessao.id);
}

#[test]
fn seq_monotonico_e_sync_incremental() {
    let repo = RepositorioSessao::em_memoria().unwrap();
    let sessao = repo.criar_sessao(nova("Sync", "painel", 1)).unwrap();
    let e2 = repo
        .registrar_evento(&sessao.id, "celular", usuario("u1", "oi"), Some(2))
        .unwrap();
    let e3 = repo
        .registrar_evento(&sessao.id, "esp32", assistente("a1", "olá"), Some(3))
        .unwrap();
    assert_eq!(e2.seq, 2);
    assert_eq!(e3.seq, 3);

    let depois_do_1 = repo.listar_eventos_apos(&sessao.id, 1, 10).unwrap();
    assert_eq!(depois_do_1.len(), 2);
    assert_eq!(depois_do_1[0].seq, 2);
    assert_eq!(depois_do_1[0].corpo_origem, "celular");
    assert_eq!(depois_do_1[1].seq, 3);

    let pagina = repo.listar_eventos_apos(&sessao.id, 1, 1).unwrap();
    assert_eq!(pagina.len(), 1);
    assert_eq!(pagina[0].seq, 2);

    let nada = repo.listar_eventos_apos(&sessao.id, 3, 10).unwrap();
    assert!(nada.is_empty());
}

#[test]
fn ramificar_nao_altera_origem_e_copia_prefixo() {
    let repo = RepositorioSessao::em_memoria().unwrap();
    let origem = repo.criar_sessao(nova("Original", "painel", 1)).unwrap();
    repo.registrar_evento(&origem.id, "painel", usuario("u1", "um"), Some(2))
        .unwrap();
    repo.registrar_evento(&origem.id, "painel", assistente("a1", "dois"), Some(3))
        .unwrap();
    repo.registrar_evento(&origem.id, "celular", usuario("u2", "três"), Some(4))
        .unwrap();

    let ramo = repo
        .ramificar_sessao(&origem.id, 3, "Ramo", "celular", Some(5))
        .unwrap();
    assert_ne!(ramo.id, origem.id);
    assert_eq!(ramo.parent_sessao_id.as_deref(), Some(origem.id.as_str()));
    assert_eq!(ramo.fork_seq, Some(3));
    assert_eq!(ramo.titulo, "Ramo");
    assert_eq!(ramo.ultimo_seq, 3);

    let origem_depois = repo.listar_eventos_apos(&origem.id, 0, 20).unwrap();
    assert_eq!(origem_depois.len(), 4);
    assert_eq!(origem_depois[3].seq, 4);

    let eventos_ramo = repo.listar_eventos_apos(&ramo.id, 0, 20).unwrap();
    assert_eq!(eventos_ramo.len(), 3);
    match &eventos_ramo[0].tipo {
        EventoSessao::SessaoCriada {
            titulo,
            parent_sessao_id,
            fork_seq,
            ..
        } => {
            assert_eq!(titulo, "Ramo");
            assert_eq!(parent_sessao_id.as_deref(), Some(origem.id.as_str()));
            assert_eq!(*fork_seq, Some(3));
        }
        outro => panic!("esperava SessaoCriada, veio {outro:?}"),
    }
    assert_eq!(eventos_ramo[1].tipo, origem_depois[1].tipo);
    assert_eq!(eventos_ramo[2].tipo, origem_depois[2].tipo);
    assert_eq!(eventos_ramo[1].seq, 2);
    assert_eq!(eventos_ramo[2].seq, 3);

    repo.registrar_evento(&ramo.id, "celular", usuario("u3", "só no ramo"), Some(6))
        .unwrap();
    assert_eq!(repo.listar_eventos_apos(&origem.id, 0, 20).unwrap().len(), 4);
    assert_eq!(repo.listar_eventos_apos(&ramo.id, 0, 20).unwrap().len(), 4);
}

#[test]
fn ramificar_sessao_arquivada_nasce_gravavel() {
    let repo = RepositorioSessao::em_memoria().unwrap();
    let origem = repo.criar_sessao(nova("Original", "painel", 1)).unwrap();
    repo.registrar_evento(&origem.id, "painel", usuario("u1", "um"), Some(2))
        .unwrap();
    repo.registrar_evento(&origem.id, "painel", EventoSessao::SessaoArquivada, Some(3))
        .unwrap();

    let ramo = repo
        .ramificar_sessao(&origem.id, 3, "Ramo vivo", "celular", Some(4))
        .unwrap();
    assert_eq!(ramo.fork_seq, Some(3));
    assert_eq!(ramo.status, StatusSessao::Ativa);
    assert_eq!(ramo.ultimo_seq, 2);

    let eventos_ramo = repo.listar_eventos_apos(&ramo.id, 0, 10).unwrap();
    assert_eq!(eventos_ramo.len(), 2);
    assert!(matches!(eventos_ramo[1].tipo, EventoSessao::MensagemUsuario { .. }));

    repo.registrar_evento(&ramo.id, "celular", assistente("a1", "sigo daqui"), Some(5))
        .unwrap();
    let origem_depois = repo.projetar_sessao(&origem.id).unwrap();
    assert_eq!(origem_depois.status, StatusSessao::Arquivada);
    assert_eq!(origem_depois.ultimo_seq, 3);
}

#[test]
fn timestamp_atrasado_nao_recua_a_atividade() {
    let repo = RepositorioSessao::em_memoria().unwrap();
    let ativa = repo.criar_sessao(nova("Ativa", "painel", 30)).unwrap();
    let outra = repo.criar_sessao(nova("Outra", "painel", 20)).unwrap();
    repo.registrar_evento(&ativa.id, "celular", usuario("u1", "oi"), Some(5))
        .unwrap();

    let lista = repo.listar_sessoes(false).unwrap();
    assert_eq!(lista[0].id, ativa.id);
    assert_eq!(lista[0].atualizado_em_ms, 30);
    assert_eq!(lista[1].id, outra.id);

    let eventos = repo.listar_eventos_apos(&ativa.id, 1, 10).unwrap();
    assert_eq!(eventos[0].timestamp_ms, 5);
}

#[test]
fn ramificar_ate_seq_1_so_cria() {
    let repo = RepositorioSessao::em_memoria().unwrap();
    let origem = repo.criar_sessao(nova("Original", "painel", 1)).unwrap();
    repo.registrar_evento(&origem.id, "painel", usuario("u1", "um"), Some(2))
        .unwrap();
    let ramo = repo
        .ramificar_sessao(&origem.id, 1, "Do zero", "painel", Some(3))
        .unwrap();
    let eventos = repo.listar_eventos_apos(&ramo.id, 0, 10).unwrap();
    assert_eq!(eventos.len(), 1);
    assert_eq!(ramo.ultimo_seq, 1);
}

#[test]
fn arquivada_sai_da_lista_padrao_e_nao_recebe_evento() {
    let repo = RepositorioSessao::em_memoria().unwrap();
    let viva = repo.criar_sessao(nova("Viva", "painel", 1)).unwrap();
    let morta = repo.criar_sessao(nova("Morta", "painel", 2)).unwrap();
    repo.registrar_evento(&morta.id, "painel", EventoSessao::SessaoArquivada, Some(3))
        .unwrap();

    let padrao = repo.listar_sessoes(false).unwrap();
    assert_eq!(padrao.len(), 1);
    assert_eq!(padrao[0].id, viva.id);

    let todas = repo.listar_sessoes(true).unwrap();
    assert_eq!(todas.len(), 2);

    let erro = repo
        .registrar_evento(&morta.id, "painel", usuario("u1", "oi"), Some(4))
        .unwrap_err();
    assert!(matches!(erro, ErroSessao::SessaoArquivada(_)));
}

#[test]
fn pausa_bloqueia_mensagem_ate_retomar() {
    let repo = RepositorioSessao::em_memoria().unwrap();
    let sessao = repo.criar_sessao(nova("Pausa", "painel", 1)).unwrap();
    repo.registrar_evento(
        &sessao.id,
        "painel",
        EventoSessao::SessaoPausada {
            motivo: "troca de corpo".into(),
        },
        Some(2),
    )
    .unwrap();

    let bloqueio = repo
        .registrar_evento(&sessao.id, "celular", usuario("u1", "oi"), Some(3))
        .unwrap_err();
    assert!(matches!(bloqueio, ErroSessao::TransicaoInvalida { .. }));

    repo.registrar_evento(&sessao.id, "celular", EventoSessao::SessaoRetomada, Some(4))
        .unwrap();
    repo.registrar_evento(&sessao.id, "celular", usuario("u1", "oi"), Some(5))
        .unwrap();
    let estado = repo.projetar_sessao(&sessao.id).unwrap();
    assert_eq!(estado.status, StatusSessao::Ativa);
    assert_eq!(estado.mensagens.len(), 1);
}

#[test]
fn exporta_jsonl_e_projeta_igual_ao_log() {
    let repo = RepositorioSessao::em_memoria().unwrap();
    let sessao = repo.criar_sessao(nova("Jsonl", "painel", 1)).unwrap();
    repo.registrar_evento(&sessao.id, "painel", usuario("u1", "oi"), Some(2))
        .unwrap();
    repo.registrar_evento(
        &sessao.id,
        "painel",
        EventoSessao::FerramentaSolicitada {
            call_id: "c1".into(),
            ferramenta: "hora".into(),
            argumentos_json: "{}".into(),
        },
        Some(3),
    )
    .unwrap();
    repo.registrar_evento(
        &sessao.id,
        "painel",
        EventoSessao::FerramentaConcluida {
            call_id: "c1".into(),
            ferramenta: "hora".into(),
            sucesso: true,
            saida_resumida: "12:00".into(),
        },
        Some(4),
    )
    .unwrap();
    repo.registrar_evento(&sessao.id, "painel", assistente("a1", "meio-dia"), Some(5))
        .unwrap();
    repo.registrar_evento(
        &sessao.id,
        "painel",
        EventoSessao::SessaoCompactada {
            ate_seq: 2,
            resumo: "usuário cumprimentou".into(),
        },
        Some(6),
    )
    .unwrap();

    let jsonl = repo.exportar_jsonl(&sessao.id).unwrap();
    let linhas: Vec<_> = jsonl.lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(linhas.len(), 6);
    let mut envelopes = Vec::new();
    for (i, linha) in linhas.iter().enumerate() {
        let env: akemi_sessao::EnvelopeEvento = serde_json::from_str(linha).unwrap();
        assert_eq!(env.seq, (i as u64) + 1);
        assert_eq!(env.sessao_id, sessao.id);
        envelopes.push(env);
    }

    let do_log = projetar(&envelopes).unwrap();
    let do_repo = repo.projetar_sessao(&sessao.id).unwrap();
    assert_eq!(do_log, do_repo);
    assert_eq!(do_repo.contagem_turnos, 1);
    assert_eq!(do_repo.mensagens[0].papel, PapelMensagem::Resumo);
    assert_eq!(do_repo.ferramentas_concluidas.len(), 1);
    assert_eq!(do_repo.ferramentas_concluidas[0].call_id, "c1");
    assert_eq!(do_repo.mensagens.last().unwrap().id, "a1");
}

#[test]
fn persiste_em_arquivo_depois_de_reabrir() {
    let dir = pasta_temp();
    let caminho = dir.join("sessoes.sqlite");
    let id;
    {
        let repo = RepositorioSessao::abrir(&caminho).unwrap();
        let sessao = repo.criar_sessao(nova("Disco", "painel", 1)).unwrap();
        repo.registrar_evento(&sessao.id, "celular", usuario("u1", "oi"), Some(2))
            .unwrap();
        id = sessao.id;
    }

    let reaberto = RepositorioSessao::abrir(&caminho).unwrap();
    let eventos = reaberto.listar_eventos_apos(&id, 0, 10).unwrap();
    assert_eq!(eventos.len(), 2);
    assert_eq!(eventos[1].corpo_origem, "celular");
    let estado = reaberto.projetar_sessao(&id).unwrap();
    assert_eq!(estado.ultimo_seq, 2);
    assert_eq!(estado.mensagens[0].texto, "oi");

    let wal = dir.join("sessoes.sqlite-wal");
    assert!(caminho.exists());
    let _ = wal;

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn recusa_ferramenta_sem_pedido_e_json_invalido() {
    let repo = RepositorioSessao::em_memoria().unwrap();
    let sessao = repo.criar_sessao(nova("Tools", "painel", 1)).unwrap();
    let json = repo
        .registrar_evento(
            &sessao.id,
            "painel",
            EventoSessao::FerramentaSolicitada {
                call_id: "c1".into(),
                ferramenta: "hora".into(),
                argumentos_json: "não-json".into(),
            },
            Some(2),
        )
        .unwrap_err();
    assert!(matches!(json, ErroSessao::ArgumentosInvalidos));

    let sem_pedido = repo
        .registrar_evento(
            &sessao.id,
            "painel",
            EventoSessao::FerramentaConcluida {
                call_id: "c1".into(),
                ferramenta: "hora".into(),
                sucesso: true,
                saida_resumida: "ok".into(),
            },
            Some(3),
        )
        .unwrap_err();
    assert!(matches!(sem_pedido, ErroSessao::EventoInvalido(_)));
}

#[test]
fn sessao_inexistente_e_campo_vazio() {
    let repo = RepositorioSessao::em_memoria().unwrap();
    let erro = repo.listar_eventos_apos("nao-existe", 0, 10).unwrap_err();
    assert!(matches!(erro, ErroSessao::SessaoNaoEncontrada(_)));

    let vazio = repo
        .criar_sessao(NovaSessao {
            titulo: "  ".into(),
            modelo: "akemi".into(),
            corpo_origem: "painel".into(),
            timestamp_ms: Some(1),
        })
        .unwrap_err();
    assert!(matches!(vazio, ErroSessao::CampoVazio("titulo")));
}

#[test]
fn corpos_diferentes_retomam_a_mesma_conversa() {
    let repo = RepositorioSessao::em_memoria().unwrap();
    let sessao = repo.criar_sessao(nova("Multi", "painel", 1)).unwrap();
    repo.registrar_evento(&sessao.id, "painel", usuario("u1", "do painel"), Some(2))
        .unwrap();

    let cursor_celular = 1;
    let sync = repo.listar_eventos_apos(&sessao.id, cursor_celular, 50).unwrap();
    assert_eq!(sync.len(), 1);
    assert_eq!(sync[0].tipo, usuario("u1", "do painel"));

    repo.registrar_evento(&sessao.id, "celular", assistente("a1", "do celular"), Some(3))
        .unwrap();
    let sync_painel = repo.listar_eventos_apos(&sessao.id, 2, 50).unwrap();
    assert_eq!(sync_painel.len(), 1);
    assert_eq!(sync_painel[0].corpo_origem, "celular");

    let estado = repo.projetar_sessao(&sessao.id).unwrap();
    assert_eq!(estado.mensagens.len(), 2);
    assert_eq!(estado.contagem_turnos, 1);
}
