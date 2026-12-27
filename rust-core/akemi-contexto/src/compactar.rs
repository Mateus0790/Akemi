//! Compactação determinística em três fases: poda, resumo e corte de emergência.

use std::collections::{HashMap, HashSet};

use crate::erro::ErroContexto;
use crate::tipos::{Mensagem, OrcamentoContexto, Papel, RelatorioCompactacao, ResultadoCompactacao};
use crate::tokens::{limitar_chars, podar_inicio_fim, prefixo_chars, ContadorTokens};

const LIMITE_CHARS_RESUMO: usize = 1600;
const LIMITE_CHARS_PONTO: usize = 140;

/// Compacta `mensagens` para caber no orçamento, com o estimador informado.
pub fn compactar_com(
    mensagens: &[Mensagem],
    orcamento: &OrcamentoContexto,
    contador: &dyn ContadorTokens,
) -> Result<ResultadoCompactacao, ErroContexto> {
    orcamento.validar()?;
    validar_mensagens(mensagens)?;

    let tokens_antes = contador.contar_mensagens(mensagens);
    let disponivel = orcamento.tokens_disponiveis();
    garantir_obrigatorias(mensagens, disponivel, contador)?;

    let mut relatorio = RelatorioCompactacao {
        tokens_antes,
        tokens_depois: tokens_antes,
        mensagens_removidas: 0,
        saidas_ferramenta_podadas: 0,
        resumo_gerado: false,
        houve_compactacao: false,
        corte_emergencia: false,
        ids_removidos: Vec::new(),
    };

    if tokens_antes <= orcamento.limiar_tokens() {
        return Ok(ResultadoCompactacao {
            mensagens: mensagens.to_vec(),
            relatorio,
        });
    }

    let mut atuais = mensagens.to_vec();

    fase_poda(&mut atuais, orcamento, false, &mut relatorio);

    if contador.contar_mensagens(&atuais) > disponivel {
        fase_resumo(&mut atuais, orcamento, &mut relatorio);
    }

    if contador.contar_mensagens(&atuais) > disponivel {
        relatorio.corte_emergencia = true;
        fase_poda(&mut atuais, orcamento, true, &mut relatorio);
        if contador.contar_mensagens(&atuais) > disponivel {
            fase_corte(&mut atuais, orcamento, contador, &mut relatorio)?;
        }
    }

    garantir_obrigatorias(&atuais, disponivel, contador)?;
    let tokens_depois = contador.contar_mensagens(&atuais);
    if tokens_depois > disponivel {
        let obrigatorios = tokens_obrigatorios(&atuais, contador);
        return Err(ErroContexto::OrcamentoInsuficiente {
            obrigatorios,
            disponivel,
        });
    }

    validar_mensagens(&atuais)?;
    let ids_finais: HashSet<String> = atuais.iter().map(|m| m.id.clone()).collect();
    relatorio.ids_removidos = mensagens
        .iter()
        .filter(|m| !ids_finais.contains(&m.id))
        .map(|m| m.id.clone())
        .collect();
    relatorio.mensagens_removidas = u32::try_from(relatorio.ids_removidos.len()).unwrap_or(u32::MAX);
    relatorio.tokens_depois = tokens_depois;
    relatorio.houve_compactacao = relatorio.saidas_ferramenta_podadas > 0
        || relatorio.resumo_gerado
        || relatorio.corte_emergencia
        || relatorio.mensagens_removidas > 0
        || atuais != mensagens;

    Ok(ResultadoCompactacao {
        mensagens: atuais,
        relatorio,
    })
}

fn validar_mensagens(mensagens: &[Mensagem]) -> Result<(), ErroContexto> {
    let mut vistos = HashSet::new();
    for mensagem in mensagens {
        if mensagem.id.trim().is_empty() {
            return Err(ErroContexto::MensagemSemId);
        }
        if !vistos.insert(mensagem.id.clone()) {
            return Err(ErroContexto::IdDuplicado(mensagem.id.clone()));
        }
    }
    Ok(())
}

fn garantir_obrigatorias(
    mensagens: &[Mensagem],
    disponivel: u32,
    contador: &dyn ContadorTokens,
) -> Result<(), ErroContexto> {
    let obrigatorios = tokens_obrigatorios(mensagens, contador);
    if obrigatorios > disponivel {
        return Err(ErroContexto::OrcamentoInsuficiente {
            obrigatorios,
            disponivel,
        });
    }
    Ok(())
}

fn tokens_obrigatorios(mensagens: &[Mensagem], contador: &dyn ContadorTokens) -> u32 {
    let ultimo = indice_ultimo_usuario(mensagens);
    mensagens.iter().enumerate().fold(0u32, |acc, (i, m)| {
        if m.e_obrigatoria(ultimo == Some(i)) {
            acc.saturating_add(contador.contar_mensagem(m))
        } else {
            acc
        }
    })
}

fn indice_ultimo_usuario(mensagens: &[Mensagem]) -> Option<usize> {
    mensagens.iter().rposition(|m| m.papel == Papel::Usuario)
}

fn intervalos_turnos(mensagens: &[Mensagem]) -> Vec<(usize, usize)> {
    let mut inicios = Vec::new();
    for (i, mensagem) in mensagens.iter().enumerate() {
        if mensagem.papel == Papel::Usuario {
            inicios.push(i);
        }
    }
    let mut turnos = Vec::new();
    for (n, inicio) in inicios.iter().enumerate() {
        let fim = inicios.get(n + 1).copied().unwrap_or(mensagens.len());
        turnos.push((*inicio, fim));
    }
    turnos
}

fn indices_protegidos(mensagens: &[Mensagem], manter: u32) -> HashSet<usize> {
    let turnos = intervalos_turnos(mensagens);
    let manter = usize::try_from(manter).unwrap_or(usize::MAX);
    let inicio_janela = turnos.len().saturating_sub(manter);
    let mut protegidos = HashSet::new();
    for (inicio, fim) in turnos.iter().skip(inicio_janela) {
        for i in *inicio..*fim {
            protegidos.insert(i);
        }
    }
    protegidos
}

fn fase_poda(
    mensagens: &mut [Mensagem],
    orcamento: &OrcamentoContexto,
    incluir_janela: bool,
    relatorio: &mut RelatorioCompactacao,
) {
    let protegidos = if incluir_janela {
        HashSet::new()
    } else {
        indices_protegidos(mensagens, orcamento.manter_ultimos_turnos)
    };
    let limite = usize::try_from(orcamento.limite_chars_ferramenta).unwrap_or(usize::MAX);
    for (i, mensagem) in mensagens.iter_mut().enumerate() {
        if mensagem.papel != Papel::ResultadoFerramenta || mensagem.fixada {
            continue;
        }
        if protegidos.contains(&i) {
            continue;
        }
        if let Some((podado, _omitidos)) = podar_inicio_fim(&mensagem.conteudo, limite) {
            mensagem.conteudo = podado;
            relatorio.saidas_ferramenta_podadas = relatorio.saidas_ferramenta_podadas.saturating_add(1);
        }
    }
}

fn fase_resumo(mensagens: &mut Vec<Mensagem>, orcamento: &OrcamentoContexto, relatorio: &mut RelatorioCompactacao) {
    let compactaveis = mascara_compactavel(mensagens, orcamento);
    if !compactaveis.iter().any(|c| *c) {
        return;
    }

    let mut ids_usados: HashSet<String> = mensagens.iter().map(|m| m.id.clone()).collect();
    let mut saida = Vec::new();
    let mut bloco: Vec<Mensagem> = Vec::new();
    for (i, mensagem) in mensagens.iter().enumerate() {
        if compactaveis[i] {
            bloco.push(mensagem.clone());
            continue;
        }
        if !bloco.is_empty() {
            saida.push(montar_resumo(&bloco, &mut ids_usados));
            bloco.clear();
            relatorio.resumo_gerado = true;
        }
        saida.push(mensagem.clone());
    }
    if !bloco.is_empty() {
        saida.push(montar_resumo(&bloco, &mut ids_usados));
        relatorio.resumo_gerado = true;
    }
    *mensagens = saida;
}

fn mascara_compactavel(mensagens: &[Mensagem], orcamento: &OrcamentoContexto) -> Vec<bool> {
    let ultimo = indice_ultimo_usuario(mensagens);
    let protegidos = indices_protegidos(mensagens, orcamento.manter_ultimos_turnos);
    let mut compactavel: Vec<bool> = mensagens
        .iter()
        .enumerate()
        .map(|(i, m)| {
            if m.e_obrigatoria(ultimo == Some(i)) {
                return false;
            }
            if protegidos.contains(&i) {
                return false;
            }
            true
        })
        .collect();

    let mut por_call: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, mensagem) in mensagens.iter().enumerate() {
        if let Some(call_id) = &mensagem.call_id {
            if mensagem.papel.e_ferramenta() {
                por_call.entry(call_id.clone()).or_default().push(i);
            }
        }
    }
    for indices in por_call.values() {
        let algum_fica = indices.iter().any(|i| !compactavel[*i]);
        if algum_fica {
            for i in indices {
                compactavel[*i] = false;
            }
        }
    }
    compactavel
}

fn montar_resumo(bloco: &[Mensagem], ids_usados: &mut HashSet<String>) -> Mensagem {
    let mut min_ts = i64::MAX;
    let mut max_ts = i64::MIN;
    let mut turnos = 0u32;
    let mut ferramentas: Vec<String> = Vec::new();
    let mut pontos: Vec<String> = Vec::new();

    for mensagem in bloco {
        min_ts = min_ts.min(mensagem.timestamp_ms);
        max_ts = max_ts.max(mensagem.timestamp_ms);
        if mensagem.papel == Papel::Usuario {
            turnos = turnos.saturating_add(1);
        }
        if let Some(nome) = &mensagem.ferramenta {
            if !ferramentas.iter().any(|f| f == nome) {
                ferramentas.push(nome.clone());
            }
        }
        if let Some(ponto) = ponto_chave(mensagem) {
            pontos.push(ponto);
        }
    }
    if turnos == 0 && !bloco.is_empty() {
        turnos = 1;
    }
    if min_ts == i64::MAX {
        min_ts = 0;
        max_ts = 0;
    }

    let mut conteudo = String::new();
    conteudo.push_str("resumo_compactacao\n");
    conteudo.push_str(&format!("turnos={turnos}\n"));
    conteudo.push_str(&format!("periodo_ms={min_ts}-{max_ts}\n"));
    conteudo.push_str(&format!("mensagens={}\n", bloco.len()));
    if ferramentas.is_empty() {
        conteudo.push_str("ferramentas=\n");
    } else {
        conteudo.push_str(&format!("ferramentas={}\n", ferramentas.join(",")));
    }
    conteudo.push_str("pontos:\n");
    for ponto in &pontos {
        conteudo.push_str("- ");
        conteudo.push_str(ponto);
        conteudo.push('\n');
    }

    Mensagem {
        id: id_resumo_unico(min_ts, max_ts, bloco.len(), ids_usados),
        papel: Papel::Resumo,
        conteudo: limitar_chars(&conteudo, LIMITE_CHARS_RESUMO),
        ferramenta: None,
        call_id: None,
        fixada: false,
        timestamp_ms: max_ts,
    }
}

fn id_resumo_unico(min_ts: i64, max_ts: i64, n: usize, ids_usados: &mut HashSet<String>) -> String {
    let base = format!("resumo-{min_ts}-{max_ts}-{n}");
    if ids_usados.insert(base.clone()) {
        return base;
    }
    let mut sufixo = 2u32;
    loop {
        let candidata = format!("{base}-{sufixo}");
        if ids_usados.insert(candidata.clone()) {
            return candidata;
        }
        sufixo = sufixo.saturating_add(1);
    }
}

fn ponto_chave(mensagem: &Mensagem) -> Option<String> {
    let bruto = mensagem.conteudo.lines().find(|l| !l.trim().is_empty())?.trim();
    if bruto.is_empty() {
        return None;
    }
    let recorte = prefixo_chars(bruto, LIMITE_CHARS_PONTO);
    Some(format!("{}: {recorte}", mensagem.papel.as_str()))
}

fn fase_corte(
    mensagens: &mut Vec<Mensagem>,
    _orcamento: &OrcamentoContexto,
    contador: &dyn ContadorTokens,
    relatorio: &mut RelatorioCompactacao,
) -> Result<(), ErroContexto> {
    let disponivel = _orcamento.tokens_disponiveis();
    while contador.contar_mensagens(mensagens) > disponivel {
        let Some(remover) = proximo_corte(mensagens) else {
            break;
        };
        let ids: HashSet<String> = remover.into_iter().collect();
        mensagens.retain(|m| !ids.contains(&m.id));
        relatorio.corte_emergencia = true;
    }
    Ok(())
}

fn proximo_corte(mensagens: &[Mensagem]) -> Option<Vec<String>> {
    let ultimo = indice_ultimo_usuario(mensagens);
    let compactavel = {
        let mut mascara: Vec<bool> = mensagens
            .iter()
            .enumerate()
            .map(|(i, m)| !m.e_obrigatoria(ultimo == Some(i)))
            .collect();
        let mut por_call: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, mensagem) in mensagens.iter().enumerate() {
            if let Some(call_id) = &mensagem.call_id {
                if mensagem.papel.e_ferramenta() {
                    por_call.entry(call_id.clone()).or_default().push(i);
                }
            }
        }
        for indices in por_call.values() {
            if indices.iter().any(|i| !mascara[*i]) {
                for i in indices {
                    mascara[*i] = false;
                }
            }
        }
        mascara
    };

    let primeiro = compactavel
        .iter()
        .enumerate()
        .find(|(i, c)| **c && mensagens[*i].papel != Papel::Resumo)
        .or_else(|| compactavel.iter().enumerate().find(|(_, c)| **c))
        .map(|(i, _)| i)?;
    let mensagem = &mensagens[primeiro];
    if let Some(call_id) = &mensagem.call_id {
        if mensagem.papel.e_ferramenta() {
            let ids: Vec<String> = mensagens
                .iter()
                .filter(|m| m.call_id.as_ref() == Some(call_id) && m.papel.e_ferramenta())
                .map(|m| m.id.clone())
                .collect();
            if !ids.is_empty() {
                return Some(ids);
            }
        }
    }
    Some(vec![mensagem.id.clone()])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokens::EstimadorTokens;

    fn orcamento_apertado() -> OrcamentoContexto {
        OrcamentoContexto::novo(520, 40, 50, 1, 40).unwrap()
    }

    fn conversa_longa() -> Vec<Mensagem> {
        let mut msgs = vec![
            Mensagem::nova("sys", Papel::Sistema, "Você é a Akemi.", 1),
            Mensagem::nova("mem", Papel::MemoriaDuravel, "O dono se chama Mateus.", 2),
        ];
        for i in 0..8 {
            let t = 10 + i * 10;
            msgs.push(Mensagem::nova(
                format!("u{i}"),
                Papel::Usuario,
                format!("pedido antigo número {i} com bastante texto para gastar tokens no orçamento"),
                t,
            ));
            msgs.push(
                Mensagem::nova(format!("c{i}"), Papel::ChamadaFerramenta, format!("args {i}"), t + 1)
                    .com_ferramenta("hora", format!("call-{i}")),
            );
            msgs.push(
                Mensagem::nova(format!("r{i}"), Papel::ResultadoFerramenta, "x".repeat(80), t + 2)
                    .com_ferramenta("hora", format!("call-{i}")),
            );
            msgs.push(Mensagem::nova(
                format!("a{i}"),
                Papel::Assistente,
                format!("resposta antiga {i} também com texto suficiente para o estimador"),
                t + 3,
            ));
        }
        msgs
    }

    #[test]
    fn abaixo_do_limiar_nao_mexe() {
        let msgs = vec![
            Mensagem::nova("sys", Papel::Sistema, "ok", 1),
            Mensagem::nova("u1", Papel::Usuario, "oi", 2),
        ];
        let orcamento = OrcamentoContexto::default();
        let resultado = compactar_com(&msgs, &orcamento, &EstimadorTokens::padrao()).unwrap();
        assert!(!resultado.relatorio.houve_compactacao);
        assert_eq!(resultado.mensagens, msgs);
    }

    #[test]
    fn preserva_obrigatorias_e_nao_quebra_par_de_ferramenta() {
        let msgs = conversa_longa();
        let resultado = compactar_com(&msgs, &orcamento_apertado(), &EstimadorTokens::padrao()).unwrap();
        let ids: Vec<_> = resultado.mensagens.iter().map(|m| m.id.as_str()).collect();
        assert!(ids.contains(&"sys"));
        assert!(ids.contains(&"mem"));
        assert!(ids.contains(&"u7"));
        for mensagem in &resultado.mensagens {
            if mensagem.papel == Papel::ChamadaFerramenta {
                let call = mensagem.call_id.as_deref().unwrap();
                assert!(resultado
                    .mensagens
                    .iter()
                    .any(|m| m.papel == Papel::ResultadoFerramenta && m.call_id.as_deref() == Some(call)));
            }
        }
        assert!(resultado.relatorio.tokens_depois <= orcamento_apertado().tokens_disponiveis());
    }

    #[test]
    fn poda_saida_antiga_de_ferramenta() {
        let msgs = conversa_longa();
        // Folga o bastante para a fase 1 resolver sem resumir.
        let orcamento = OrcamentoContexto::novo(4000, 100, 10, 1, 40).unwrap();
        let resultado = compactar_com(&msgs, &orcamento, &EstimadorTokens::padrao()).unwrap();
        let antiga = resultado.mensagens.iter().find(|m| m.id == "r0").unwrap();
        assert!(antiga.conteudo.contains("omitidos="));
        let recente = resultado.mensagens.iter().find(|m| m.id == "r7").unwrap();
        assert_eq!(recente.conteudo, "x".repeat(80));
        assert!(resultado.relatorio.saidas_ferramenta_podadas > 0);
    }

    #[test]
    fn resumo_e_deterministico() {
        let msgs = conversa_longa();
        let a = compactar_com(&msgs, &orcamento_apertado(), &EstimadorTokens::padrao()).unwrap();
        let b = compactar_com(&msgs, &orcamento_apertado(), &EstimadorTokens::padrao()).unwrap();
        assert_eq!(a, b);
        assert!(a.relatorio.resumo_gerado);
        let resumo = a.mensagens.iter().find(|m| m.papel == Papel::Resumo).unwrap();
        assert!(resumo.conteudo.contains("turnos="));
        assert!(resumo.conteudo.contains("periodo_ms="));
        assert!(resumo.conteudo.contains("ferramentas="));
        assert!(resumo.conteudo.contains("pontos:"));
    }

    #[test]
    fn obrigatorias_acima_do_orcamento_falham() {
        let msgs = vec![
            Mensagem::nova("sys", Papel::Sistema, "S".repeat(400), 1),
            Mensagem::nova("u1", Papel::Usuario, "pedido", 2),
        ];
        let orcamento = OrcamentoContexto::novo(40, 10, 80, 1, 20).unwrap();
        let erro = compactar_com(&msgs, &orcamento, &EstimadorTokens::padrao()).unwrap_err();
        assert!(matches!(erro, ErroContexto::OrcamentoInsuficiente { .. }));
    }

    #[test]
    fn resumo_nao_colide_com_id_existente() {
        let primeira = compactar_com(&conversa_longa(), &orcamento_apertado(), &EstimadorTokens::padrao()).unwrap();
        let id_resumo = primeira
            .mensagens
            .iter()
            .find(|m| m.papel == Papel::Resumo)
            .unwrap()
            .id
            .clone();

        let mut msgs = conversa_longa();
        msgs.push(Mensagem::nova(
            id_resumo.clone(),
            Papel::Assistente,
            "id propositalmente igual ao resumo gerado",
            200,
        ));
        let resultado = compactar_com(&msgs, &orcamento_apertado(), &EstimadorTokens::padrao()).unwrap();
        let mut ids = HashSet::new();
        for mensagem in &resultado.mensagens {
            assert!(ids.insert(mensagem.id.clone()), "id duplicado: {}", mensagem.id);
        }
        assert!(resultado.mensagens.iter().any(|m| m.id == id_resumo));
        let segunda = compactar_com(&resultado.mensagens, &orcamento_apertado(), &EstimadorTokens::padrao());
        assert!(segunda.is_ok(), "segunda compactação não pode falhar por id duplicado");
    }

    #[test]
    fn mensagem_fixada_permanece() {
        let mut msgs = conversa_longa();
        msgs[2] = msgs[2].clone().fixar();
        let resultado = compactar_com(&msgs, &orcamento_apertado(), &EstimadorTokens::padrao()).unwrap();
        assert!(resultado.mensagens.iter().any(|m| m.id == "u0" && m.fixada));
    }
}
