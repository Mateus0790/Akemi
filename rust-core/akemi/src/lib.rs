//! Biblioteca do executável `akemi`: CLI, status local e auto-update.

pub mod caminhos;
pub mod cli;
pub mod comandos;

pub use crate::cli::{parse_args, texto_ajuda, Pedido};
pub use crate::comandos::VERSAO;

/// Ponto de entrada compartilhado pelo binário.
pub fn executar(args: &[String]) -> i32 {
    akemi_atualizador::limpar_residuos_do_processo();
    match parse_args(args) {
        Ok(Pedido::Ajuda) => {
            print!("{}", texto_ajuda());
            0
        }
        Ok(Pedido::Versao) => {
            println!("{}", comandos::versao());
            0
        }
        Ok(Pedido::Painel { pasta }) => match comandos::abrir_painel(pasta) {
            Ok(()) => 0,
            Err(err) => {
                eprintln!("{err}");
                1
            }
        },
        Ok(Pedido::Status {
            checar_atualizacao,
            repo,
        }) => imprimir(comandos::status(checar_atualizacao, &repo)),
        Ok(Pedido::Sessoes) => imprimir(comandos::sessoes()),
        Ok(Pedido::Auditoria) => imprimir(comandos::auditoria()),
        Ok(Pedido::Ferramentas) => imprimir(comandos::ferramentas()),
        Ok(Pedido::Configurar { pasta }) => {
            let args: Vec<String> = pasta
                .map(|p| vec![p.to_string_lossy().into_owned()])
                .unwrap_or_default();
            akemi_setup::executar(&args)
        }
        Ok(Pedido::Atualizar { checar, repo }) => imprimir(comandos::atualizar(checar, &repo)),
        Err(err) => {
            eprintln!("{err}");
            2
        }
    }
}

fn imprimir(resultado: Result<String, String>) -> i32 {
    match resultado {
        Ok(texto) => {
            println!("{texto}");
            0
        }
        Err(err) => {
            eprintln!("{err}");
            1
        }
    }
}
