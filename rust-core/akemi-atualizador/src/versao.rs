//! Comparação semver de tags de Release (`v1.2.3` ou `1.2.3`).

use semver::Version;

use crate::erro::ErroAtualizacao;

/// Tira o prefixo `v`/`V` e interpreta a tag como semver.
pub fn parse_versao(texto: &str) -> Result<Version, ErroAtualizacao> {
    let limpo = texto.trim();
    let sem_prefixo = limpo
        .strip_prefix('v')
        .or_else(|| limpo.strip_prefix('V'))
        .unwrap_or(limpo);
    Version::parse(sem_prefixo).map_err(|_| ErroAtualizacao::VersaoInvalida {
        origem: "tag",
        valor: texto.to_string(),
    })
}

/// `true` se `candidata` é estritamente mais nova que `atual`.
pub fn e_mais_nova(atual: &str, candidata: &str) -> Result<bool, ErroAtualizacao> {
    let atual = parse_versao(atual).map_err(|_| ErroAtualizacao::VersaoInvalida {
        origem: "atual",
        valor: atual.to_string(),
    })?;
    let candidata = parse_versao(candidata)?;
    Ok(candidata > atual)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn aceita_tag_com_e_sem_v() {
        assert_eq!(parse_versao("1.2.3").unwrap(), Version::new(1, 2, 3));
        assert_eq!(parse_versao("v1.2.3").unwrap(), Version::new(1, 2, 3));
        assert_eq!(parse_versao("V0.1.0").unwrap(), Version::new(0, 1, 0));
    }

    #[test]
    fn compara_semver_e_nao_texto() {
        assert!(e_mais_nova("0.9.0", "0.10.0").unwrap());
        assert!(!e_mais_nova("0.10.0", "0.9.0").unwrap());
        assert!(!e_mais_nova("1.0.0", "v1.0.0").unwrap());
        assert!(e_mais_nova("v1.0.0", "1.0.1").unwrap());
    }

    #[test]
    fn pre_release_e_menor_que_a_final() {
        assert!(e_mais_nova("1.0.0-alpha.1", "1.0.0").unwrap());
        assert!(e_mais_nova("1.0.0-alpha.1", "1.0.0-alpha.2").unwrap());
        assert!(!e_mais_nova("1.0.0", "1.0.0-rc.1").unwrap());
        assert!(!e_mais_nova("1.0.0-beta", "1.0.0-alpha").unwrap());
    }

    #[test]
    fn recusa_tag_que_nao_e_semver() {
        assert!(parse_versao("latest").is_err());
        assert!(parse_versao("v1.2").is_err());
        assert!(e_mais_nova("1.0.0", "não-é-versão").is_err());
    }
}
