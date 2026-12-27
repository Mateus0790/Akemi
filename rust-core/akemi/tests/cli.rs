//! Smoke local do parser e dos comandos que não abrem janela nem rede.

use akemi::cli::{parse_args, Pedido};
use akemi::comandos;

#[test]
fn parse_status_e_ajuda() {
    assert_eq!(
        parse_args(&["status".into()]).unwrap(),
        Pedido::Status {
            checar_atualizacao: false,
            repo: "Mateus0790/Akemi".into()
        }
    );
    assert_eq!(parse_args(&["ajuda".into()]).unwrap(), Pedido::Ajuda);
}

#[test]
fn versao_menciona_modulos() {
    let texto = comandos::versao();
    assert!(texto.contains(comandos::VERSAO));
    assert!(texto.contains("akemi-registro"));
    assert!(texto.contains("akemi-sessao"));
    assert!(texto.contains("akemi-ferramentas"));
    assert!(texto.contains("akemi-contexto"));
}

#[test]
fn status_sem_rede_nao_quebra() {
    let texto = comandos::status(false, "Mateus0790/Akemi").unwrap();
    assert!(texto.contains("versão:"));
    assert!(texto.contains("pasta de dados:"));
    assert!(texto.contains("não consultada"));
}

#[test]
fn sessoes_auditoria_e_ferramentas_sem_banco() {
    let sessoes = comandos::sessoes().unwrap();
    assert!(sessoes.contains("akemi-sessao") || sessoes.contains("sessão"));
    let auditoria = comandos::auditoria().unwrap();
    assert!(auditoria.contains("akemi-registro") || auditoria.contains("registro"));
    let ferramentas = comandos::ferramentas().unwrap();
    assert!(ferramentas.contains("akemi-ferramentas"));
}
