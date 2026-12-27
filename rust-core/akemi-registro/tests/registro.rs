//! Testes do registro durável e da fila de confirmações.

use std::fs;
use std::path::PathBuf;

use akemi_registro::{
    Decisao, ErroRegistro, EstadoConfirmacao, FiltroRegistros, NivelAcao, NovoPedido, NovoRegistro, Registro, Trust,
};
use chrono::{TimeZone, Utc};
use uuid::Uuid;

fn t0() -> chrono::DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 27, 12, 0, 0).unwrap()
}

fn t_mais(segundos: i64) -> chrono::DateTime<Utc> {
    t0() + chrono::Duration::seconds(segundos)
}

fn pedido(acao: &str, origem: Trust, criado: chrono::DateTime<Utc>, expira: chrono::DateTime<Utc>) -> NovoPedido {
    NovoPedido {
        acao: acao.into(),
        resumo_humano: format!("Posso {acao}?"),
        parametros_json: r#"{"alvo":"Discord"}"#.into(),
        origem,
        criado_em: criado,
        expira_em: expira,
    }
}

fn registro_simples(acao: &str, origem: Trust, decisao: Decisao) -> NovoRegistro {
    NovoRegistro {
        acao: acao.into(),
        parametros_json: "{}".into(),
        origem,
        nivel: NivelAcao::Free,
        decisao,
        ator: None,
        motivo: None,
        resultado_resumo: None,
        criado_em: Some(t0()),
    }
}

fn pasta_temp() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("akemi-registro-{}", Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn varias_confirmacoes_simultaneas_nao_se_sobrescrevem() {
    let registro = Registro::em_memoria().unwrap();
    let a = registro
        .enfileirar(pedido("abrir_programa", Trust::Owner, t0(), t_mais(60)))
        .unwrap();
    let b = registro
        .enfileirar(pedido("fechar_programa", Trust::System, t0(), t_mais(90)))
        .unwrap();
    assert_ne!(a.id, b.id);

    let pendentes = registro.listar_pendentes(t_mais(1)).unwrap();
    assert_eq!(pendentes.len(), 2);
    let ids: Vec<_> = pendentes.iter().map(|p| p.id.as_str()).collect();
    assert!(ids.contains(&a.id.as_str()));
    assert!(ids.contains(&b.id.as_str()));
    assert_eq!(pendentes.iter().find(|p| p.id == a.id).unwrap().acao, "abrir_programa");
    assert_eq!(pendentes.iter().find(|p| p.id == b.id).unwrap().acao, "fechar_programa");
}

#[test]
fn expiracao_automatica_ao_listar_e_ao_varrer() {
    let registro = Registro::em_memoria().unwrap();
    let vivo = registro
        .enfileirar(pedido("abrir_programa", Trust::Owner, t0(), t_mais(120)))
        .unwrap();
    let morto = registro
        .enfileirar(pedido("enviar_msg", Trust::Owner, t0(), t_mais(30)))
        .unwrap();

    let pendentes = registro.listar_pendentes(t_mais(31)).unwrap();
    assert_eq!(pendentes.len(), 1);
    assert_eq!(pendentes[0].id, vivo.id);

    let logs = registro
        .listar(&FiltroRegistros {
            decisao: Some(Decisao::Expirada),
            ..FiltroRegistros::default()
        })
        .unwrap();
    assert_eq!(logs.len(), 1);
    assert_eq!(logs[0].acao, "enviar_msg");

    let n = registro.expirar_vencidas(t_mais(200)).unwrap();
    assert_eq!(n, 1);
    assert!(registro.listar_pendentes(t_mais(200)).unwrap().is_empty());

    let erro = registro.aprovar(&morto.id, Trust::Owner, t_mais(200)).unwrap_err();
    assert!(matches!(erro, ErroRegistro::ConfirmacaoExpirada(_)));
}

#[test]
fn publico_nao_enfileira_e_nao_aprova() {
    let registro = Registro::em_memoria().unwrap();
    let bloqueio = registro
        .enfileirar(pedido("abrir_programa", Trust::Public, t0(), t_mais(60)))
        .unwrap_err();
    assert!(matches!(bloqueio, ErroRegistro::OrigemPublicaBloqueada));
    assert!(registro.listar_pendentes(t0()).unwrap().is_empty());

    let logs = registro
        .listar(&FiltroRegistros {
            decisao: Some(Decisao::BloqueadaPorOrigem),
            origem: Some(Trust::Public),
            ..FiltroRegistros::default()
        })
        .unwrap();
    assert_eq!(logs.len(), 1);
    assert_eq!(logs[0].acao, "abrir_programa");

    let item = registro
        .enfileirar(pedido("abrir_programa", Trust::Owner, t0(), t_mais(60)))
        .unwrap();
    let recusa = registro.aprovar(&item.id, Trust::Public, t_mais(1)).unwrap_err();
    assert!(matches!(recusa, ErroRegistro::OrigemPublicaBloqueada));

    let ainda = registro.listar_pendentes(t_mais(1)).unwrap();
    assert_eq!(ainda.len(), 1);
    assert_eq!(ainda[0].id, item.id);
    assert_eq!(ainda[0].estado, EstadoConfirmacao::Pendente);

    let logs_bloqueio = registro
        .listar(&FiltroRegistros {
            decisao: Some(Decisao::BloqueadaPorOrigem),
            ..FiltroRegistros::default()
        })
        .unwrap();
    assert_eq!(logs_bloqueio.len(), 2);

    let sistema = registro.aprovar(&item.id, Trust::System, t_mais(2)).unwrap_err();
    assert!(matches!(sistema, ErroRegistro::AprovadorNaoAutorizado));
    assert_eq!(registro.listar_pendentes(t_mais(2)).unwrap().len(), 1);

    let ok = registro.aprovar(&item.id, Trust::Owner, t_mais(3)).unwrap();
    assert_eq!(ok.estado, EstadoConfirmacao::Aprovada);
    assert!(registro.listar_pendentes(t_mais(3)).unwrap().is_empty());
}

#[test]
fn redige_sensiveis_antes_de_persistir() {
    let registro = Registro::em_memoria().unwrap();
    let gravado = registro
        .registrar(NovoRegistro {
            acao: "enviar_msg".into(),
            parametros_json: r#"{"email":"ana@example.com","chave":"sk-abcdefghijklmnopqrstuvwxyz"}"#.into(),
            origem: Trust::Owner,
            nivel: NivelAcao::Confirm,
            decisao: Decisao::Negada,
            ator: Some("dono".into()),
            motivo: Some("cpf 123.456.789-09".into()),
            resultado_resumo: Some("Bearer tok_abc e ghp_abcdefghijklmnopqrstuvwxyz1234".into()),
            criado_em: Some(t0()),
        })
        .unwrap();

    assert!(!gravado.parametros_json.contains("ana@example.com"));
    assert!(!gravado.parametros_json.contains("sk-abcdefghijklmnopqrstuvwxyz"));
    assert!(!gravado.motivo.as_deref().unwrap().contains("123.456.789-09"));
    assert!(!gravado.resultado_resumo.as_deref().unwrap().contains("tok_abc"));
    assert!(!gravado.resultado_resumo.as_deref().unwrap().contains("ghp_"));

    let lido = &registro.listar(&FiltroRegistros::default()).unwrap()[0];
    assert_eq!(lido.parametros_json, gravado.parametros_json);
    assert!(lido.parametros_json.contains("[e-mail]"));
    assert!(lido.motivo.as_deref().unwrap().contains("[cpf]"));

    let item = registro
        .enfileirar(NovoPedido {
            acao: "enviar_msg".into(),
            resumo_humano: "mando para ana@example.com?".into(),
            parametros_json: r#"{"para":"ana@example.com"}"#.into(),
            origem: Trust::Owner,
            criado_em: t0(),
            expira_em: t_mais(60),
        })
        .unwrap();
    assert!(!item.resumo_humano.contains("ana@example.com"));
    assert!(!item.parametros_json.contains("ana@example.com"));
}

#[test]
fn persiste_em_arquivo_depois_de_reabrir() {
    let dir = pasta_temp();
    let caminho = dir.join("registro.sqlite");
    let id_log;
    let id_fila;
    {
        let registro = Registro::abrir(&caminho).unwrap();
        let gravado = registro
            .registrar(registro_simples("hora", Trust::Owner, Decisao::Executada))
            .unwrap();
        id_log = gravado.id;
        let item = registro
            .enfileirar(pedido("abrir_programa", Trust::Owner, t0(), t_mais(60)))
            .unwrap();
        id_fila = item.id;
    }

    let reaberto = Registro::abrir(&caminho).unwrap();
    let logs = reaberto.listar(&FiltroRegistros::default()).unwrap();
    assert_eq!(logs.len(), 1);
    assert_eq!(logs[0].id, id_log);
    assert_eq!(logs[0].acao, "hora");

    let pendentes = reaberto.listar_pendentes(t_mais(1)).unwrap();
    assert_eq!(pendentes.len(), 1);
    assert_eq!(pendentes[0].id, id_fila);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn filtros_de_consulta_e_exportacao_jsonl() {
    let registro = Registro::em_memoria().unwrap();
    registro
        .registrar(NovoRegistro {
            criado_em: Some(t0()),
            ..registro_simples("hora", Trust::Owner, Decisao::Executada)
        })
        .unwrap();
    registro
        .registrar(NovoRegistro {
            criado_em: Some(t_mais(1)),
            ..registro_simples("abrir_programa", Trust::Owner, Decisao::Confirmada)
        })
        .unwrap();
    registro
        .registrar(NovoRegistro {
            criado_em: Some(t_mais(2)),
            nivel: NivelAcao::Confirm,
            ..registro_simples("abrir_programa", Trust::Public, Decisao::BloqueadaPorOrigem)
        })
        .unwrap();
    registro
        .registrar(NovoRegistro {
            criado_em: Some(t_mais(3)),
            ..registro_simples("clima", Trust::System, Decisao::Erro)
        })
        .unwrap();

    let so_abrir = registro
        .listar(&FiltroRegistros {
            acao: Some("abrir_programa".into()),
            ..FiltroRegistros::default()
        })
        .unwrap();
    assert_eq!(so_abrir.len(), 2);

    let so_publico = registro
        .listar(&FiltroRegistros {
            origem: Some(Trust::Public),
            ..FiltroRegistros::default()
        })
        .unwrap();
    assert_eq!(so_publico.len(), 1);
    assert_eq!(so_publico[0].decisao, Decisao::BloqueadaPorOrigem);

    let so_confirmada = registro
        .listar(&FiltroRegistros {
            decisao: Some(Decisao::Confirmada),
            ..FiltroRegistros::default()
        })
        .unwrap();
    assert_eq!(so_confirmada.len(), 1);

    let pagina = registro
        .listar(&FiltroRegistros {
            limite: Some(2),
            offset: Some(1),
            ..FiltroRegistros::default()
        })
        .unwrap();
    assert_eq!(pagina.len(), 2);
    assert_eq!(pagina[0].acao, "abrir_programa");
    assert_eq!(pagina[1].acao, "abrir_programa");

    let jsonl = registro
        .exportar_jsonl(&FiltroRegistros {
            origem: Some(Trust::Owner),
            ..FiltroRegistros::default()
        })
        .unwrap();
    let linhas: Vec<_> = jsonl.lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(linhas.len(), 2);
    for linha in &linhas {
        let v: serde_json::Value = serde_json::from_str(linha).unwrap();
        assert_eq!(v["origem"], "Owner");
        assert!(v.get("id").is_some());
        assert!(v.get("criado_em").is_some());
        assert!(v.get("acao").is_some());
    }
}

#[test]
fn recusar_so_o_dono_e_item_ja_decidido_falha() {
    let registro = Registro::em_memoria().unwrap();
    let item = registro
        .enfileirar(pedido("abrir_programa", Trust::Owner, t0(), t_mais(60)))
        .unwrap();
    let publico = registro
        .recusar(&item.id, Trust::Public, Some("não"), t_mais(1))
        .unwrap_err();
    assert!(matches!(publico, ErroRegistro::OrigemPublicaBloqueada));

    let recusado = registro
        .recusar(&item.id, Trust::Owner, Some("dono recusou"), t_mais(2))
        .unwrap();
    assert_eq!(recusado.estado, EstadoConfirmacao::Recusada);

    let de_novo = registro.aprovar(&item.id, Trust::Owner, t_mais(3)).unwrap_err();
    assert!(matches!(de_novo, ErroRegistro::ConfirmacaoJaDecidida(_)));
}

#[test]
fn aprovar_expirado_falha() {
    let registro = Registro::em_memoria().unwrap();
    let item = registro
        .enfileirar(pedido("abrir_programa", Trust::Owner, t0(), t_mais(10)))
        .unwrap();
    let erro = registro.aprovar(&item.id, Trust::Owner, t_mais(11)).unwrap_err();
    assert!(matches!(erro, ErroRegistro::ConfirmacaoExpirada(_)));

    // A expiração precisa ficar gravada mesmo quando aprovar devolve erro.
    assert!(registro.listar_pendentes(t_mais(11)).unwrap().is_empty());
    let logs = registro
        .listar(&FiltroRegistros {
            decisao: Some(Decisao::Expirada),
            ..FiltroRegistros::default()
        })
        .unwrap();
    assert_eq!(logs.len(), 1);
    assert_eq!(logs[0].acao, "abrir_programa");

    let de_novo = registro.aprovar(&item.id, Trust::Owner, t_mais(12)).unwrap_err();
    assert!(matches!(de_novo, ErroRegistro::ConfirmacaoExpirada(_)));
}

#[test]
fn recusar_expirado_persiste_a_expiracao() {
    let registro = Registro::em_memoria().unwrap();
    let item = registro
        .enfileirar(pedido("enviar_msg", Trust::Owner, t0(), t_mais(10)))
        .unwrap();
    let erro = registro
        .recusar(&item.id, Trust::Owner, Some("tarde demais"), t_mais(11))
        .unwrap_err();
    assert!(matches!(erro, ErroRegistro::ConfirmacaoExpirada(_)));
    assert!(registro.listar_pendentes(t_mais(11)).unwrap().is_empty());
}
