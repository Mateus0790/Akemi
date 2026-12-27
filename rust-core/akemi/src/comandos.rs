//! Implementação dos subcomandos. Falha vira mensagem, nunca pânico.

use std::path::Path;

use akemi_atualizador::{self, ResultadoAplicacao, REPO_PADRAO};
use akemi_ferramentas::CarregadorSkills;
use akemi_registro::{FiltroRegistros, Registro};
use akemi_sessao::RepositorioSessao;
use chrono::Utc;

use crate::caminhos::{banco_registro, banco_sessoes, pasta_dados, pasta_skills, raiz_akemi};

pub const VERSAO: &str = env!("CARGO_PKG_VERSION");

const MODULOS: &[&str] = &[
    "akemi-painel",
    "akemi-registro",
    "akemi-ferramentas",
    "akemi-sessao",
    "akemi-contexto",
    "akemi-atualizador",
];

pub fn versao() -> String {
    format!(
        "Akemi {VERSAO}\nalvo: {} {}\nmódulos: {}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        MODULOS.join(", ")
    )
}

pub fn status(checar_atualizacao: bool, repo: &str) -> Result<String, String> {
    let raiz = raiz_akemi();
    let dados = pasta_dados(&raiz);
    let mut linhas = vec![
        format!("versão: {VERSAO}"),
        format!("alvo: {} {}", std::env::consts::OS, std::env::consts::ARCH),
        format!("pasta da Akemi: {}", raiz.display()),
        format!("pasta de dados: {}", dados.display()),
        format!("crates: {}", MODULOS.join(", ")),
        format!("sessões: {}", descrever_arquivo(&banco_sessoes(&raiz))),
        format!("auditoria: {}", descrever_arquivo(&banco_registro(&raiz))),
        format!("skills: {}", descrever_arquivo(&pasta_skills(&raiz))),
    ];
    if checar_atualizacao {
        match akemi_atualizador::checar(repo, VERSAO) {
            Ok(rel) if rel.tem_atualizacao => {
                linhas.push(format!(
                    "atualização: {} disponível (você está em {})",
                    rel.versao_remota, rel.versao_atual
                ));
            }
            Ok(rel) => linhas.push(format!("atualização: em dia ({})", rel.versao_atual)),
            Err(err) => linhas.push(format!("atualização: não consegui consultar ({err})")),
        }
    } else {
        linhas.push("atualização: não consultada (use `akemi status --checar` ou `akemi atualizar --checar`)".into());
    }
    Ok(linhas.join("\n"))
}

fn descrever_arquivo(caminho: &Path) -> String {
    if caminho.exists() {
        format!("encontrado em {}", caminho.display())
    } else {
        format!("ainda não existe ({})", caminho.display())
    }
}

pub fn sessoes() -> Result<String, String> {
    let raiz = raiz_akemi();
    let banco = banco_sessoes(&raiz);
    if !banco.exists() {
        return Ok(format!(
            "nenhuma sessão ainda (não achei {}). O crate akemi-sessao está integrado.",
            banco.display()
        ));
    }
    let repo = RepositorioSessao::abrir(&banco).map_err(|e| format!("não abri as sessões: {e}"))?;
    let lista = repo
        .listar_sessoes(true)
        .map_err(|e| format!("não listei as sessões: {e}"))?;
    if lista.is_empty() {
        return Ok("nenhuma sessão gravada.".into());
    }
    let mut linhas = vec![format!("{} sessão(ões):", lista.len())];
    for sessao in lista.iter().take(20) {
        linhas.push(format!(
            "- {}  {}  [{}]  seq {}",
            sessao.id,
            sessao.titulo,
            sessao.status.as_str(),
            sessao.ultimo_seq
        ));
        match repo.listar_eventos_apos(&sessao.id, sessao.ultimo_seq.saturating_sub(5), 5) {
            Ok(eventos) => {
                for ev in eventos {
                    linhas.push(format!("    seq {}  {}  ({})", ev.seq, ev.tipo.nome(), ev.corpo_origem));
                }
            }
            Err(err) => linhas.push(format!("    (não li eventos: {err})")),
        }
    }
    Ok(linhas.join("\n"))
}

pub fn auditoria() -> Result<String, String> {
    let raiz = raiz_akemi();
    let banco = banco_registro(&raiz);
    if !banco.exists() {
        return Ok(format!(
            "nenhum registro ainda (não achei {}). O crate akemi-registro está integrado.",
            banco.display()
        ));
    }
    let registro = Registro::abrir(&banco).map_err(|e| format!("não abri a auditoria: {e}"))?;
    let recentes = registro
        .listar(&FiltroRegistros {
            limite: Some(20),
            ..FiltroRegistros::default()
        })
        .map_err(|e| format!("não listei a auditoria: {e}"))?;
    let pendentes = registro
        .listar_pendentes(Utc::now())
        .map_err(|e| format!("não listei a fila: {e}"))?;

    let mut linhas = vec![format!("registros recentes: {}", recentes.len())];
    if recentes.is_empty() {
        linhas.push("- nenhum".into());
    }
    for item in recentes {
        linhas.push(format!(
            "- {}  {}  {}  {}  {}",
            item.criado_em,
            item.acao,
            item.origem.as_str(),
            item.decisao.as_str(),
            item.resultado_resumo.unwrap_or_default()
        ));
    }
    linhas.push(format!("confirmações pendentes: {}", pendentes.len()));
    if pendentes.is_empty() {
        linhas.push("- nenhuma".into());
    }
    for item in pendentes {
        linhas.push(format!(
            "- {}  {}  {}  expira {}",
            item.id, item.acao, item.resumo_humano, item.expira_em
        ));
    }
    Ok(linhas.join("\n"))
}

pub fn ferramentas() -> Result<String, String> {
    let raiz = raiz_akemi();
    let pasta = pasta_skills(&raiz);
    let registro = akemi_ferramentas::RegistroFerramentas::novo();
    let orcamento = akemi_contexto::OrcamentoContexto::default();

    let mut linhas = vec![
        format!("catálogo em memória: {} ferramenta(s)", registro.quantidade()),
        "o crate akemi-ferramentas está integrado (política e skills).".into(),
        format!(
            "contexto: orçamento padrão de {} tokens (crate akemi-contexto)",
            orcamento.limite_tokens
        ),
    ];

    if !pasta.is_dir() {
        linhas.push(format!("nenhuma pasta de skills em {}", pasta.display()));
        return Ok(linhas.join("\n"));
    }

    let relatorio = CarregadorSkills::novo().carregar_diretorio(&pasta);
    linhas.push(format!("skills carregadas: {}", relatorio.skills.len()));
    if relatorio.skills.is_empty() {
        linhas.push("- nenhuma".into());
    }
    for skill in relatorio.skills {
        linhas.push(format!("- {}  {}", skill.nome, skill.descricao));
    }
    if !relatorio.erros.is_empty() {
        linhas.push(format!("arquivos recusados: {}", relatorio.erros.len()));
        for erro in relatorio.erros {
            linhas.push(format!("- {}  {}", erro.caminho, erro.motivo));
        }
    }
    Ok(linhas.join("\n"))
}

pub fn atualizar(checar: bool, repo: &str) -> Result<String, String> {
    let repo = if repo.trim().is_empty() { REPO_PADRAO } else { repo };
    akemi_atualizador::validar_repo(repo).map_err(|e| e.to_string())?;
    if checar {
        let rel = akemi_atualizador::checar(repo, VERSAO).map_err(|e| e.to_string())?;
        if rel.tem_atualizacao {
            return Ok(format!(
                "há atualização: {} → {} (asset {})\nrode `akemi atualizar` para aplicar.",
                rel.versao_atual, rel.versao_remota, rel.asset
            ));
        }
        return Ok(format!("você já está em {}, a mais recente.", rel.versao_atual));
    }

    match akemi_atualizador::aplicar_no_processo(repo, VERSAO).map_err(|e| e.to_string())? {
        ResultadoAplicacao::JaAtualizado(rel) => Ok(format!("você já está em {}, a mais recente.", rel.versao_atual)),
        ResultadoAplicacao::Atualizado { relatorio, executavel } => Ok(format!(
            "atualizei {} → {}.\nreinicie {} para usar a versão nova.",
            relatorio.versao_atual,
            relatorio.versao_remota,
            executavel.display()
        )),
    }
}

pub fn abrir_painel(pasta: Option<std::path::PathBuf>) -> Result<(), String> {
    akemi_painel::executar_painel_em(pasta).map_err(|e| format!("não abri o painel: {e}"))
}
