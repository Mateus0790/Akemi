//! Mascara dado sensível antes de gravar no SQLite.
//!
//! Cobre e-mail, CPF, chaves (`sk-...`, `ghp_...`, `AIza...`, `nvapi-...` e
//! parentes) e tokens `Bearer ...`. A redação vale para texto solto e para
//! cada string dentro de um JSON.

use regex::Regex;
use serde_json::Value;
use std::sync::OnceLock;

use crate::erro::ErroRegistro;
use crate::tipos::parametros_ou_objeto;

fn email_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\b[\w.+-]+@[\w-]+\.[\w.]+\b").expect("regex de e-mail"))
}

fn cpf_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\b\d{3}\.?\d{3}\.?\d{3}-?\d{2}\b").expect("regex de CPF"))
}

fn bearer_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)\bBearer\s+[A-Za-z0-9._\-+=/]+").expect("regex de Bearer"))
}

fn secret_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"\b(sk-[A-Za-z0-9_-]{8,}|nvapi-[A-Za-z0-9_-]{16,}|gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}|AIza[0-9A-Za-z_-]{20,}|oauth:[a-z0-9]{20,}|xox[abpr]-[A-Za-z0-9-]{10,}|AKIA[0-9A-Z]{16})\b",
        )
        .expect("regex de chave")
    })
}

/// Mascara e-mails, CPFs, chaves e tokens Bearer em texto livre.
pub fn redigir_texto(texto: &str) -> String {
    let sem_bearer = bearer_re().replace_all(texto, "Bearer [chave]");
    let sem_chave = secret_re().replace_all(&sem_bearer, "[chave]");
    let sem_email = email_re().replace_all(&sem_chave, "[e-mail]");
    cpf_re().replace_all(&sem_email, "[cpf]").into_owned()
}

fn redigir_valor(valor: &mut Value) {
    match valor {
        Value::String(s) => *s = redigir_texto(s),
        Value::Array(itens) => {
            for item in itens {
                redigir_valor(item);
            }
        }
        Value::Object(mapa) => {
            let mut novo = serde_json::Map::new();
            for (chave, mut item) in std::mem::take(mapa) {
                redigir_valor(&mut item);
                novo.insert(chave_unica(&novo, redigir_texto(&chave)), item);
            }
            *mapa = novo;
        }
        _ => {}
    }
}

fn chave_unica(mapa: &serde_json::Map<String, Value>, chave: String) -> String {
    if !mapa.contains_key(&chave) {
        return chave;
    }
    let mut n = 2;
    loop {
        let candidata = format!("{chave}_{n}");
        if !mapa.contains_key(&candidata) {
            return candidata;
        }
        n += 1;
    }
}

/// Interpreta `parametros_json`, mascara as strings e devolve JSON compacto.
pub fn redigir_json(texto: &str) -> Result<String, ErroRegistro> {
    let bruto = parametros_ou_objeto(texto);
    let mut valor: Value = serde_json::from_str(bruto).map_err(|_| ErroRegistro::ParametrosInvalidos)?;
    redigir_valor(&mut valor);
    Ok(serde_json::to_string(&valor)?)
}

/// Mascara um campo opcional de texto (`motivo`, `resultado_resumo`).
pub fn redigir_opcional(texto: Option<&str>) -> Option<String> {
    texto.map(redigir_texto)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mascara_email_cpf_e_chaves() {
        let bruto = "contato mateus@example.com cpf 123.456.789-09 chave sk-abcdefghijklmnopqrstuvwxyz ghp_abcdefghijklmnopqrstuvwxyz1234 AIzaSyA-abcdefghijklmnopqrstuvwx Bearer tok_abc.def";
        let limpo = redigir_texto(bruto);
        assert!(!limpo.contains("mateus@example.com"));
        assert!(!limpo.contains("123.456.789-09"));
        assert!(!limpo.contains("sk-abcdefghijklmnopqrstuvwxyz"));
        assert!(!limpo.contains("ghp_abcdefghijklmnopqrstuvwxyz1234"));
        assert!(!limpo.contains("AIzaSyA-abcdefghijklmnopqrstuvwx"));
        assert!(!limpo.contains("tok_abc.def"));
        assert!(limpo.contains("[e-mail]"));
        assert!(limpo.contains("[cpf]"));
        assert!(limpo.contains("[chave]"));
        assert!(limpo.contains("Bearer [chave]"));
    }

    #[test]
    fn mascara_strings_dentro_do_json() {
        let json = r#"{"email":"ana@example.com","nota":"cpf 12345678909","n":1}"#;
        let limpo = redigir_json(json).unwrap();
        assert!(!limpo.contains("ana@example.com"));
        assert!(!limpo.contains("12345678909"));
        assert!(limpo.contains("[e-mail]"));
        assert!(limpo.contains("[cpf]"));
        assert!(limpo.contains("\"n\":1"));
    }

    #[test]
    fn mascara_chaves_do_json() {
        let json = r#"{"ana@example.com":"ok","sk-abcdefghijklmnopqrstuvwxyz":"x"}"#;
        let limpo = redigir_json(json).unwrap();
        assert!(!limpo.contains("ana@example.com"));
        assert!(!limpo.contains("sk-abcdefghijklmnopqrstuvwxyz"));
        assert!(limpo.contains("[e-mail]"));
        assert!(limpo.contains("[chave]"));
    }

    #[test]
    fn json_vazio_vira_objeto() {
        assert_eq!(redigir_json("").unwrap(), "{}");
        assert_eq!(redigir_json("   ").unwrap(), "{}");
    }

    #[test]
    fn json_invalido_e_erro() {
        assert!(matches!(redigir_json("{nao"), Err(ErroRegistro::ParametrosInvalidos)));
    }
}
