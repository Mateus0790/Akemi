//! Parsing da linha de comando. Sem `unwrap()`: argumento inválido vira mensagem em português.

use std::path::PathBuf;

use akemi_atualizador::REPO_PADRAO;

/// O que o usuário pediu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pedido {
    Painel { pasta: Option<PathBuf> },
    Versao,
    Status { checar_atualizacao: bool, repo: String },
    Sessoes,
    Auditoria,
    Ferramentas,
    Configurar { pasta: Option<PathBuf> },
    Atualizar { checar: bool, repo: String },
    Ajuda,
}

/// Interpreta `args` **sem** o nome do programa.
pub fn parse_args(args: &[String]) -> Result<Pedido, String> {
    if args.is_empty() {
        return Ok(Pedido::Painel { pasta: None });
    }

    let primeiro = args[0].as_str();
    if primeiro == "-h" || primeiro == "--help" || primeiro == "ajuda" {
        return Ok(Pedido::Ajuda);
    }
    if primeiro == "-V" || primeiro == "--version" {
        return Ok(Pedido::Versao);
    }

    match primeiro {
        "painel" => {
            let pasta = args.get(1).map(PathBuf::from);
            if args.len() > 1 + usize::from(pasta.is_some()) {
                return Err("uso: akemi painel [pasta-da-akemi]".into());
            }
            Ok(Pedido::Painel { pasta })
        }
        "versao" | "versão" => {
            if args.len() > 1 {
                return Err("uso: akemi versao".into());
            }
            Ok(Pedido::Versao)
        }
        "status" => parse_status(&args[1..]),
        "sessoes" | "sessões" => {
            if args.len() > 1 {
                return Err("uso: akemi sessoes".into());
            }
            Ok(Pedido::Sessoes)
        }
        "auditoria" => {
            if args.len() > 1 {
                return Err("uso: akemi auditoria".into());
            }
            Ok(Pedido::Auditoria)
        }
        "ferramentas" => {
            if args.len() > 1 {
                return Err("uso: akemi ferramentas".into());
            }
            Ok(Pedido::Ferramentas)
        }
        "configurar" => {
            let pasta = args.get(1).map(PathBuf::from);
            if args.len() > 1 + usize::from(pasta.is_some()) {
                return Err("uso: akemi configurar [pasta-da-akemi]".into());
            }
            Ok(Pedido::Configurar { pasta })
        }
        "atualizar" => parse_atualizar(&args[1..]),
        outro => Err(format!("comando desconhecido: {outro}\n\n{}", texto_ajuda())),
    }
}

fn parse_status(args: &[String]) -> Result<Pedido, String> {
    let mut checar_atualizacao = false;
    let mut repo = REPO_PADRAO.to_string();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--checar" => checar_atualizacao = true,
            "--repo" => {
                i += 1;
                let Some(valor) = args.get(i) else {
                    return Err("faltou o valor de --repo (ex.: Mateus0790/Akemi)".into());
                };
                repo = valor.clone();
            }
            outro => return Err(format!("opção desconhecida em status: {outro}")),
        }
        i += 1;
    }
    Ok(Pedido::Status {
        checar_atualizacao,
        repo,
    })
}

fn parse_atualizar(args: &[String]) -> Result<Pedido, String> {
    let mut checar = false;
    let mut repo = REPO_PADRAO.to_string();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--checar" => checar = true,
            "--repo" => {
                i += 1;
                let Some(valor) = args.get(i) else {
                    return Err("faltou o valor de --repo (ex.: Mateus0790/Akemi)".into());
                };
                repo = valor.clone();
            }
            outro => return Err(format!("opção desconhecida em atualizar: {outro}")),
        }
        i += 1;
    }
    Ok(Pedido::Atualizar { checar, repo })
}

pub fn texto_ajuda() -> String {
    "\
Akemi — executável único em Rust

Uso:
  akemi                     abre o painel desktop
  akemi painel [pasta]      abre o painel (opcionalmente numa pasta)
  akemi versao              mostra a versão, o alvo e os módulos
  akemi --version           o mesmo que versao
  akemi status [--checar] [--repo dono/nome]
  akemi sessoes             lista sessões e eventos recentes
  akemi auditoria           lista o log recente e a fila de confirmações
  akemi ferramentas         lista skills/ferramentas carregadas
  akemi configurar [pasta]  wizard de primeira vez (sem editar .env na mão)
  akemi atualizar [--checar] [--repo dono/nome]
  akemi ajuda               mostra esta ajuda
"
    .to_string()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn args(itens: &[&str]) -> Vec<String> {
        itens.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn sem_argumento_abre_o_painel() {
        assert_eq!(parse_args(&[]).unwrap(), Pedido::Painel { pasta: None });
        assert_eq!(parse_args(&args(&["painel"])).unwrap(), Pedido::Painel { pasta: None });
    }

    #[test]
    fn versao_e_flags() {
        assert_eq!(parse_args(&args(&["versao"])).unwrap(), Pedido::Versao);
        assert_eq!(parse_args(&args(&["--version"])).unwrap(), Pedido::Versao);
        assert_eq!(parse_args(&args(&["-V"])).unwrap(), Pedido::Versao);
    }

    #[test]
    fn atualizar_le_flags() {
        assert_eq!(
            parse_args(&args(&["atualizar", "--checar", "--repo", "Dono/Repo"])).unwrap(),
            Pedido::Atualizar {
                checar: true,
                repo: "Dono/Repo".into()
            }
        );
        assert!(parse_args(&args(&["atualizar", "--repo"])).is_err());
        assert!(parse_args(&args(&["explodir"])).is_err());
    }
}
