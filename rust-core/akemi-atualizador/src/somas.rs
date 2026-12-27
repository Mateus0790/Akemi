//! Leitura e conferência de `SHA256SUMS.txt`.

use sha2::{Digest, Sha256};

use crate::erro::ErroAtualizacao;

/// Calcula o SHA-256 em hexadecimal minúsculo.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    hex_minusculo(&digest)
}

fn hex_minusculo(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut saida = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        saida.push(HEX[(b >> 4) as usize] as char);
        saida.push(HEX[(b & 0x0f) as usize] as char);
    }
    saida
}

/// Procura o hash de `arquivo` em um `SHA256SUMS.txt` no formato `hash  nome` ou `hash *nome`.
pub fn hash_esperado<'a>(somas: &'a str, arquivo: &str) -> Result<&'a str, ErroAtualizacao> {
    if somas.trim().is_empty() {
        return Err(ErroAtualizacao::SomasAusentes);
    }
    for linha in somas.lines() {
        let linha = linha.trim();
        if linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        let Some((hash, resto)) = linha.split_once(char::is_whitespace) else {
            continue;
        };
        let nome = resto.trim().trim_start_matches('*');
        let nome = nome.rsplit(['/', '\\']).next().unwrap_or(nome);
        if nome == arquivo {
            let hash = hash.trim();
            if hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) {
                return Ok(hash);
            }
            return Err(ErroAtualizacao::Mensagem(format!(
                "hash inválido em SHA256SUMS.txt para {arquivo}"
            )));
        }
    }
    Err(ErroAtualizacao::HashAusente(arquivo.to_string()))
}

/// Recusa se o hash calculado não for exatamente o de `SHA256SUMS.txt`.
pub fn conferir_sha256(bytes: &[u8], somas: &str, arquivo: &str) -> Result<String, ErroAtualizacao> {
    let esperado = hash_esperado(somas, arquivo)?.to_ascii_lowercase();
    let obtido = sha256_hex(bytes);
    if obtido != esperado {
        return Err(ErroAtualizacao::HashInvalido {
            arquivo: arquivo.to_string(),
            esperado,
            obtido,
        });
    }
    Ok(obtido)
}

#[cfg(test)]
mod testes {
    use super::*;

    const CONTEUDO: &[u8] = b"akemi-bytes";

    fn somas_validas() -> String {
        format!("{}  akemi-windows-x86_64.zip\n", sha256_hex(CONTEUDO))
    }

    #[test]
    fn aceita_hash_igual() {
        let hash = conferir_sha256(CONTEUDO, &somas_validas(), "akemi-windows-x86_64.zip").unwrap();
        assert_eq!(hash, sha256_hex(CONTEUDO));
    }

    #[test]
    fn aceita_asterisco_e_maiusculas() {
        let hash = sha256_hex(CONTEUDO).to_ascii_uppercase();
        let somas = format!("{hash} *akemi-linux-x86_64.tar.gz\n");
        conferir_sha256(CONTEUDO, &somas, "akemi-linux-x86_64.tar.gz").unwrap();
    }

    #[test]
    fn recusa_hash_diferente() {
        let somas = format!("{}  akemi-windows-x86_64.zip\n", "0".repeat(64));
        let err = conferir_sha256(CONTEUDO, &somas, "akemi-windows-x86_64.zip").unwrap_err();
        assert!(matches!(err, ErroAtualizacao::HashInvalido { .. }));
    }

    #[test]
    fn recusa_arquivo_ausente_nas_somas() {
        let err = conferir_sha256(CONTEUDO, &somas_validas(), "akemi-linux-x86_64.tar.gz").unwrap_err();
        assert!(matches!(err, ErroAtualizacao::HashAusente(_)));
    }

    #[test]
    fn recusa_somas_vazias() {
        let err = conferir_sha256(CONTEUDO, "   \n", "akemi-windows-x86_64.zip").unwrap_err();
        assert!(matches!(err, ErroAtualizacao::SomasAusentes));
    }
}
