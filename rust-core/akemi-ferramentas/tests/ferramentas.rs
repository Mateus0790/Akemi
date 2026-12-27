//! Testes de integração do registro, da política e do carregador de skills.

use std::fs;
use std::path::{Path, PathBuf};

use akemi_ferramentas::{
    CarregadorSkills, DecisaoExecucao, DefinicaoFerramenta, ErroFerramentas, NivelRisco, PoliticaExecucao,
    RegistroFerramentas, Trust,
};
use serde_json::json;

fn pasta_temp(prefixo: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "{prefixo}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn escrever(dir: &Path, relativo: &str, texto: &str) {
    let caminho = dir.join(relativo);
    if let Some(pai) = caminho.parent() {
        fs::create_dir_all(pai).unwrap();
    }
    fs::write(caminho, texto).unwrap();
}

fn ferramenta(
    nome: &str,
    risco: NivelRisco,
    confirmar: bool,
    corpos: &[&str],
    obrigatorios: &[&str],
) -> DefinicaoFerramenta {
    DefinicaoFerramenta {
        nome: nome.into(),
        descricao: format!("ferramenta {nome}"),
        risco,
        parametros_obrigatorios: obrigatorios.iter().map(|s| (*s).to_string()).collect(),
        schema_json: json!({"type": "object"}),
        requer_confirmacao: confirmar,
        corpos_permitidos: corpos.iter().map(|s| (*s).to_string()).collect(),
    }
}

fn registro_padrao() -> RegistroFerramentas {
    let mut registro = RegistroFerramentas::novo();
    registro
        .registrar(ferramenta("hora", NivelRisco::Leitura, false, &[], &[]))
        .unwrap();
    registro
        .registrar(ferramenta("anotar", NivelRisco::Escrita, false, &["pc"], &["texto"]))
        .unwrap();
    registro
        .registrar(ferramenta("apagar", NivelRisco::Destrutiva, false, &["pc"], &["alvo"]))
        .unwrap();
    registro
        .registrar(ferramenta("desligar", NivelRisco::Sistema, true, &["pc"], &[]))
        .unwrap();
    registro
        .registrar(ferramenta("servo", NivelRisco::Escrita, false, &["esp32"], &["angulo"]))
        .unwrap();
    registro
}

#[test]
fn registro_lista_por_corpo_e_valida_chamada() {
    let registro = registro_padrao();
    let pc: Vec<_> = registro
        .listar_para_corpo("pc")
        .iter()
        .map(|f| f.nome.as_str())
        .collect();
    assert_eq!(pc, vec!["anotar", "apagar", "desligar", "hora"]);

    let esp: Vec<_> = registro
        .listar_para_corpo("esp32")
        .iter()
        .map(|f| f.nome.as_str())
        .collect();
    assert_eq!(esp, vec!["hora", "servo"]);

    registro.validar_chamada("anotar", r#"{"texto":"leite"}"#).unwrap();
    let erro = registro.validar_chamada("anotar", "{}").unwrap_err();
    assert!(matches!(erro, ErroFerramentas::ParametroObrigatorioAusente(_)));
}

#[test]
fn politica_publica_trusted_e_owner() {
    let registro = registro_padrao();
    let hora = registro.obter("hora").unwrap();
    let anotar = registro.obter("anotar").unwrap();
    let apagar = registro.obter("apagar").unwrap();
    let desligar = registro.obter("desligar").unwrap();

    let fechada = PoliticaExecucao::nova();
    assert!(fechada.avaliar(hora, Trust::Public, "pc").e_negacao());
    assert!(fechada.avaliar(anotar, Trust::Public, "pc").e_negacao());
    assert!(fechada.avaliar(apagar, Trust::Public, "pc").e_negacao());
    assert!(fechada.avaliar(desligar, Trust::Public, "pc").e_negacao());

    let publica = PoliticaExecucao::nova().com_leitura_publica(true);
    assert_eq!(publica.avaliar(hora, Trust::Public, "pc"), DecisaoExecucao::Permitir);
    assert!(publica.avaliar(anotar, Trust::Public, "pc").e_negacao());

    assert_eq!(fechada.avaliar(hora, Trust::System, "pc"), DecisaoExecucao::Permitir);
    assert!(matches!(
        fechada.avaliar(anotar, Trust::System, "pc"),
        DecisaoExecucao::ExigirConfirmacao { .. }
    ));
    assert!(fechada.avaliar(apagar, Trust::System, "pc").e_negacao());
    assert!(fechada.avaliar(desligar, Trust::System, "pc").e_negacao());

    let trusted_confirma = PoliticaExecucao::nova()
        .trusted_pode_confirmar_destrutiva()
        .trusted_pode_confirmar_sistema();
    assert!(matches!(
        trusted_confirma.avaliar(apagar, Trust::System, "pc"),
        DecisaoExecucao::ExigirConfirmacao { .. }
    ));
    assert!(!trusted_confirma.avaliar(apagar, Trust::System, "pc").e_permitir());

    assert_eq!(fechada.avaliar(hora, Trust::Owner, "pc"), DecisaoExecucao::Permitir);
    assert_eq!(fechada.avaliar(anotar, Trust::Owner, "pc"), DecisaoExecucao::Permitir);
    assert!(matches!(
        fechada.avaliar(apagar, Trust::Owner, "pc"),
        DecisaoExecucao::ExigirConfirmacao { .. }
    ));
    assert!(matches!(
        fechada.avaliar(desligar, Trust::Owner, "pc"),
        DecisaoExecucao::ExigirConfirmacao { .. }
    ));

    let allow = PoliticaExecucao::nova().permitir_owner_sem_confirmar("apagar");
    assert_eq!(allow.avaliar(apagar, Trust::Owner, "pc"), DecisaoExecucao::Permitir);
}

#[test]
fn esp32_nao_roda_acao_de_pc() {
    let registro = registro_padrao();
    let politica = PoliticaExecucao::nova().com_leitura_publica(true);
    let anotar = registro.obter("anotar").unwrap();
    for origem in [Trust::Owner, Trust::System, Trust::Public] {
        let d = politica.avaliar(anotar, origem, "esp32");
        assert!(d.e_negacao(), "{origem:?} no esp32 deveria negar: {d:?}");
    }
    let servo = registro.obter("servo").unwrap();
    assert!(matches!(
        politica.avaliar(servo, Trust::System, "esp32"),
        DecisaoExecucao::ExigirConfirmacao { .. }
    ));
    assert!(politica.avaliar(servo, Trust::Owner, "pc").e_negacao());
}

#[test]
fn carrega_diretorio_de_skills_com_relatorio() {
    let dir = pasta_temp("akemi-ferramentas-skills");
    escrever(
        &dir,
        "clima/SKILL.md",
        "---\nname: clima\ndescription: consulta o tempo\ntags: [casa]\ntools: [hora]\n---\n# Clima\n",
    );
    escrever(
        &dir,
        "notas/SKILL.md",
        "---\nname: notas\ndescription: guarda fatos\ntools:\n  - anotar\n---\nUse anotar.\n",
    );
    escrever(&dir, "quebrada/SKILL.md", "isto nao e uma skill\n");
    escrever(
        &dir,
        "clone/SKILL.md",
        "---\nname: clima\ndescription: outra clima\n---\nclone\n",
    );

    let rel = CarregadorSkills::novo().carregar_diretorio(&dir);
    let nomes: Vec<_> = rel.skills.iter().map(|s| s.nome.as_str()).collect();
    assert_eq!(nomes, vec!["clima", "notas"]);
    assert_eq!(rel.skills[0].tools, vec!["hora"]);
    assert!(rel.skills[1].corpo.contains("Use anotar."));
    assert!(rel.erros.iter().any(|e| e.motivo.contains("colisão")));
    assert!(rel.erros.iter().any(|e| e.caminho.contains("quebrada")));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn diretorio_ilegivel_nao_impede_irmaos() {
    let dir = pasta_temp("akemi-ferramentas-ilegivel");
    escrever(&dir, "boa/SKILL.md", "---\nname: boa\ndescription: segue\n---\nok\n");
    escrever(
        &dir,
        "depois/SKILL.md",
        "---\nname: depois\ndescription: tambem segue\n---\nok\n",
    );
    let bloqueada = dir.join("aaa-bloqueada");
    fs::create_dir_all(&bloqueada).unwrap();
    escrever(
        &bloqueada,
        "SKILL.md",
        "---\nname: oculta\ndescription: nao deve aparecer\n---\nnao\n",
    );

    let bloqueou = bloquear_leitura(&bloqueada);
    let rel = CarregadorSkills::novo().carregar_diretorio(&dir);
    if bloqueou {
        let nomes: Vec<_> = rel.skills.iter().map(|s| s.nome.as_str()).collect();
        assert!(nomes.contains(&"boa"), "{nomes:?} {:?}", rel.erros);
        assert!(nomes.contains(&"depois"), "{nomes:?} {:?}", rel.erros);
        assert!(!nomes.contains(&"oculta"), "{nomes:?}");
        assert!(
            rel.erros.iter().any(|e| e.caminho.contains("aaa-bloqueada")),
            "{:?}",
            rel.erros
        );
        liberar_leitura(&bloqueada);
    }
    let _ = fs::remove_dir_all(&dir);
}

fn bloquear_leitura(caminho: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if fs::set_permissions(caminho, fs::Permissions::from_mode(0o000)).is_err() {
            return false;
        }
        fs::read_dir(caminho).is_err()
    }
    #[cfg(windows)]
    {
        let status = std::process::Command::new("icacls")
            .arg(caminho)
            .args(["/deny", "Everyone:(OI)(CI)(RX)"])
            .status();
        matches!(status, Ok(s) if s.success()) && fs::read_dir(caminho).is_err()
    }
}

fn liberar_leitura(caminho: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(caminho, fs::Permissions::from_mode(0o755));
    }
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("icacls")
            .arg(caminho)
            .args(["/remove:d", "Everyone"])
            .status();
    }
}

#[test]
fn parse_arquivo_recusa_nome_com_traversal() {
    let dir = pasta_temp("akemi-ferramentas-trav");
    escrever(&dir, "SKILL.md", "---\nname: ../fora\ndescription: ruim\n---\nnao\n");
    let erro = CarregadorSkills::novo()
        .parse_arquivo(dir.join("SKILL.md"))
        .unwrap_err();
    assert!(matches!(erro, ErroFerramentas::NomeInvalido(_)));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn trust_do_registro_e_o_mesmo_tipo() {
    let origem: akemi_registro::Trust = Trust::System;
    assert_eq!(origem.as_str(), "System");
    assert_eq!(Trust::Public.as_str(), "Public");
    assert!(Trust::Owner.e_dono());
}
