//! Testes de integração do motor de orçamento e compactação.

use akemi_contexto::{
    compactar, compactar_com, ContadorTokens, ErroContexto, EstimadorTokens, Mensagem, OrcamentoContexto, Papel,
    SessaoCompactada,
};

fn msg(id: &str, papel: Papel, conteudo: &str, ts: i64) -> Mensagem {
    Mensagem::nova(id, papel, conteudo, ts)
}

fn ferramenta(id: &str, papel: Papel, conteudo: &str, nome: &str, call: &str, ts: i64) -> Mensagem {
    Mensagem::nova(id, papel, conteudo, ts).com_ferramenta(nome, call)
}

fn historico_com_ferramentas(turnos: usize, tamanho_saida: usize) -> Vec<Mensagem> {
    let mut msgs = vec![
        msg("sys", Papel::Sistema, "Você é a Akemi, assistente pessoal.", 1),
        msg("mem", Papel::MemoriaDuravel, "O dono prefere respostas curtas.", 2),
    ];
    for i in 0..turnos {
        let t = 100 + (i as i64) * 10;
        msgs.push(msg(
            &format!("u{i}"),
            Papel::Usuario,
            &format!("Por favor rode a ferramenta no turno {i} e explique o resultado com calma."),
            t,
        ));
        msgs.push(ferramenta(
            &format!("c{i}"),
            Papel::ChamadaFerramenta,
            &format!("{{\"turno\":{i}}}"),
            "buscar",
            &format!("call-{i}"),
            t + 1,
        ));
        msgs.push(ferramenta(
            &format!("r{i}"),
            Papel::ResultadoFerramenta,
            &"resultado ".repeat(tamanho_saida),
            "buscar",
            &format!("call-{i}"),
            t + 2,
        ));
        msgs.push(msg(
            &format!("a{i}"),
            Papel::Assistente,
            &format!("Pronto, o turno {i} terminou e o resultado já foi conferido."),
            t + 3,
        ));
    }
    msgs
}

#[test]
fn compactacao_completa_cabe_no_orcamento_e_preserva_o_essencial() {
    let msgs = historico_com_ferramentas(10, 80);
    let orcamento = OrcamentoContexto::novo(380, 40, 50, 2, 60).unwrap();
    let resultado = compactar(&msgs, &orcamento).unwrap();

    assert!(resultado.relatorio.houve_compactacao);
    assert!(resultado.relatorio.tokens_depois <= orcamento.tokens_disponiveis());
    assert!(resultado.relatorio.tokens_depois <= resultado.relatorio.tokens_antes);

    let ids: Vec<&str> = resultado.mensagens.iter().map(|m| m.id.as_str()).collect();
    assert!(ids.contains(&"sys"));
    assert!(ids.contains(&"mem"));
    assert!(ids.contains(&"u9"), "último pedido do usuário precisa ficar");

    for mensagem in &resultado.mensagens {
        if mensagem.papel == Papel::ChamadaFerramenta {
            let call = mensagem.call_id.as_deref().expect("call_id");
            assert!(
                resultado
                    .mensagens
                    .iter()
                    .any(|m| { m.papel == Papel::ResultadoFerramenta && m.call_id.as_deref() == Some(call) }),
                "par da chamada {call} foi quebrado"
            );
        }
        if mensagem.papel == Papel::ResultadoFerramenta {
            let call = mensagem.call_id.as_deref().expect("call_id");
            assert!(
                resultado
                    .mensagens
                    .iter()
                    .any(|m| { m.papel == Papel::ChamadaFerramenta && m.call_id.as_deref() == Some(call) }),
                "par do resultado {call} foi quebrado"
            );
        }
    }
}

#[test]
fn poda_utf8_nao_parte_emoji_nem_acento() {
    let saida = format!("{}{}{}", "á".repeat(30), "😀".repeat(50), "ç".repeat(30));
    let msgs = vec![
        msg("sys", Papel::Sistema, "sistema", 1),
        msg("u0", Papel::Usuario, "turno antigo", 2),
        ferramenta("c0", Papel::ChamadaFerramenta, "args", "ocr", "call-0", 3),
        ferramenta("r0", Papel::ResultadoFerramenta, &saida, "ocr", "call-0", 4),
        msg("a0", Papel::Assistente, "vi a tela", 5),
        msg("u1", Papel::Usuario, "turno recente", 6),
        msg("a1", Papel::Assistente, "ok", 7),
    ];
    let orcamento = OrcamentoContexto::novo(800, 50, 10, 1, 64).unwrap();
    let resultado = compactar(&msgs, &orcamento).unwrap();
    let podada = resultado
        .mensagens
        .iter()
        .find(|m| m.id == "r0")
        .expect("resultado antigo permanece, só podado");
    assert!(podada.conteudo.contains("[[akemi:poda omitidos="));
    assert!(podada.conteudo.starts_with('á'));
    assert!(podada.conteudo.ends_with('ç'));
    assert!(podada.conteudo.is_char_boundary(podada.conteudo.len()));
    let _ = podada.conteudo.chars().count();
}

#[test]
fn resumo_traz_faixa_turnos_ferramentas_e_pontos() {
    let msgs = historico_com_ferramentas(8, 4);
    let orcamento = OrcamentoContexto::novo(520, 40, 40, 1, 400).unwrap();
    let resultado = compactar(&msgs, &orcamento).unwrap();
    assert!(resultado.relatorio.resumo_gerado);
    let resumo = resultado
        .mensagens
        .iter()
        .find(|m| m.papel == Papel::Resumo)
        .expect("resumo");
    assert!(resumo.conteudo.contains("turnos="));
    assert!(resumo.conteudo.contains("periodo_ms="));
    assert!(resumo.conteudo.contains("ferramentas=buscar"));
    assert!(resumo.conteudo.contains("pontos:"));
    assert!(resumo.conteudo.contains("Usuario:"));
}

#[test]
fn sessao_salva_e_restaura() {
    let msgs = historico_com_ferramentas(8, 4);
    let orcamento = OrcamentoContexto::novo(260, 20, 40, 2, 400).unwrap();
    let sessao = SessaoCompactada::capturar(&msgs, &orcamento).unwrap();
    let json = sessao.para_json().unwrap();
    let restaurada = SessaoCompactada::de_json(&json).unwrap();
    assert_eq!(sessao, restaurada);
    let historico = restaurada.restaurar();
    assert!(historico.iter().any(|m| m.papel == Papel::Sistema));
    assert!(historico.iter().any(|m| m.id == "u7"));
    assert_eq!(restaurada.orcamento, orcamento);
}

#[test]
fn tokenizador_plugavel_altera_a_conta() {
    struct SempreUm;
    impl ContadorTokens for SempreUm {
        fn contar_texto(&self, _texto: &str) -> u32 {
            1
        }
        fn overhead_mensagem(&self) -> u32 {
            0
        }
    }

    let msgs = vec![
        msg("sys", Papel::Sistema, "sistema longo ".repeat(20).as_str(), 1),
        msg("u1", Papel::Usuario, "oi", 2),
    ];
    let padrao = EstimadorTokens::padrao().contar_mensagens(&msgs);
    let plugado = SempreUm.contar_mensagens(&msgs);
    assert!(padrao > plugado);

    let orcamento = OrcamentoContexto::default();
    let resultado = compactar_com(&msgs, &orcamento, &SempreUm).unwrap();
    assert_eq!(resultado.relatorio.tokens_antes, plugado);
}

#[test]
fn ids_duplicados_e_orcamento_invalido_falham() {
    let msgs = vec![msg("x", Papel::Usuario, "a", 1), msg("x", Papel::Assistente, "b", 2)];
    let erro = compactar(&msgs, &OrcamentoContexto::default()).unwrap_err();
    assert!(matches!(erro, ErroContexto::IdDuplicado(_)));

    let ruim = OrcamentoContexto {
        limite_tokens: 10,
        reserva_resposta: 10,
        ..OrcamentoContexto::default()
    };
    let erro = compactar(&[msg("u", Papel::Usuario, "oi", 1)], &ruim).unwrap_err();
    assert!(matches!(erro, ErroContexto::ReservaInvalida { .. }));
}

#[test]
fn obrigatorio_maior_que_disponivel_e_erro_tipado() {
    let msgs = vec![
        msg("sys", Papel::Sistema, &"instrução ".repeat(80), 1),
        msg("mem", Papel::MemoriaDuravel, &"fato ".repeat(80), 2),
        msg("u1", Papel::Usuario, &"pedido ".repeat(80), 3),
    ];
    let orcamento = OrcamentoContexto::novo(50, 10, 80, 1, 20).unwrap();
    let erro = compactar(&msgs, &orcamento).unwrap_err();
    match erro {
        ErroContexto::OrcamentoInsuficiente {
            obrigatorios,
            disponivel,
        } => {
            assert!(obrigatorios > disponivel);
            assert_eq!(disponivel, 40);
        }
        outro => panic!("esperava OrcamentoInsuficiente, veio {outro:?}"),
    }
}

#[test]
fn compactar_duas_vezes_e_estavel() {
    let msgs = historico_com_ferramentas(9, 20);
    let orcamento = OrcamentoContexto::novo(320, 30, 50, 2, 50).unwrap();
    let primeira = compactar(&msgs, &orcamento).unwrap();
    let segunda = compactar(&primeira.mensagens, &orcamento).unwrap();
    assert_eq!(primeira.mensagens, segunda.mensagens);
    assert!(!segunda.relatorio.houve_compactacao || segunda.relatorio.tokens_depois <= orcamento.tokens_disponiveis());
}
