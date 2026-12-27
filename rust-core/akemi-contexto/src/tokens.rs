//! Estimativa determinística de tokens e recorte UTF-8 seguro.
//!
//! O estimador padrão conta escalares Unicode (nunca bytes soltos) e soma um
//! overhead estrutural por mensagem. Um tokenizador real entra pelo trait
//! [`ContadorTokens`].

use crate::tipos::Mensagem;

/// Conta tokens de texto e de mensagens. Implementações futuras podem plugar
/// um tokenizador de verdade sem mudar o compactador.
pub trait ContadorTokens {
    fn contar_texto(&self, texto: &str) -> u32;

    fn contar_mensagem(&self, mensagem: &Mensagem) -> u32 {
        let mut total = self.overhead_mensagem();
        total = total.saturating_add(self.contar_texto(mensagem.papel.as_str()));
        total = total.saturating_add(self.contar_texto(&mensagem.conteudo));
        if let Some(ferramenta) = &mensagem.ferramenta {
            total = total.saturating_add(self.contar_texto(ferramenta));
        }
        if let Some(call_id) = &mensagem.call_id {
            total = total.saturating_add(self.contar_texto(call_id));
        }
        total
    }

    fn contar_mensagens(&self, mensagens: &[Mensagem]) -> u32 {
        mensagens
            .iter()
            .fold(0u32, |acc, m| acc.saturating_add(self.contar_mensagem(m)))
    }

    fn overhead_mensagem(&self) -> u32 {
        4
    }
}

/// Heurística estável: `ceil(chars / chars_por_token)` mais overhead por
/// mensagem. Independente de locale e de crate externo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EstimadorTokens {
    pub chars_por_token: u32,
    pub overhead_por_mensagem: u32,
}

impl Default for EstimadorTokens {
    fn default() -> Self {
        Self::padrao()
    }
}

impl EstimadorTokens {
    pub const fn padrao() -> Self {
        Self {
            chars_por_token: 4,
            overhead_por_mensagem: 4,
        }
    }
}

impl ContadorTokens for EstimadorTokens {
    fn contar_texto(&self, texto: &str) -> u32 {
        let chars = contar_chars(texto);
        if chars == 0 {
            return 0;
        }
        let por = self.chars_por_token.max(1);
        chars.div_ceil(por)
    }

    fn overhead_mensagem(&self) -> u32 {
        self.overhead_por_mensagem
    }
}

/// Quantidade de escalares Unicode. Não parte caractere multi-byte.
pub fn contar_chars(texto: &str) -> u32 {
    u32::try_from(texto.chars().count()).unwrap_or(u32::MAX)
}

/// Prefixo com no máximo `max_chars` escalares, sem cortar UTF-8 no meio.
pub fn prefixo_chars(texto: &str, max_chars: usize) -> &str {
    match texto.char_indices().nth(max_chars) {
        Some((idx, _)) => &texto[..idx],
        None => texto,
    }
}

/// Sufixo com no máximo `max_chars` escalares, sem cortar UTF-8 no meio.
pub fn sufixo_chars(texto: &str, max_chars: usize) -> &str {
    let total = texto.chars().count();
    if max_chars >= total {
        return texto;
    }
    let pular = total - max_chars;
    match texto.char_indices().nth(pular) {
        Some((idx, _)) => &texto[idx..],
        None => "",
    }
}

/// Recorta `texto` para caber em `max_chars`, preservando início e fim e
/// inserindo um marcador com a quantidade omitida. `None` se já cabe.
pub fn podar_inicio_fim(texto: &str, max_chars: usize) -> Option<(String, u32)> {
    let chars: Vec<char> = texto.chars().collect();
    if chars.len() <= max_chars {
        return None;
    }

    let mut omitidos = chars.len();
    let mut marcador = marcador_poda(omitidos);
    for _ in 0..4 {
        let marcador_chars = marcador.chars().count();
        let disponivel = max_chars.saturating_sub(marcador_chars);
        if disponivel < 2 {
            let so_marcador = if marcador_chars <= max_chars {
                marcador.clone()
            } else {
                prefixo_chars(&marcador, max_chars).to_string()
            };
            let omitidos_finais = u32::try_from(chars.len()).unwrap_or(u32::MAX);
            if so_marcador.chars().count() < chars.len() {
                return Some((so_marcador, omitidos_finais));
            }
            return None;
        }
        let prefixo_len = disponivel / 2;
        let sufixo_len = disponivel - prefixo_len;
        omitidos = chars.len().saturating_sub(prefixo_len + sufixo_len);
        let novo = marcador_poda(omitidos);
        if novo == marcador {
            let prefixo = prefixo_chars(texto, prefixo_len);
            let sufixo = sufixo_chars(texto, sufixo_len);
            let mut saida = String::with_capacity(prefixo.len() + marcador.len() + sufixo.len());
            saida.push_str(prefixo);
            saida.push_str(&marcador);
            saida.push_str(sufixo);
            return Some((saida, u32::try_from(omitidos).unwrap_or(u32::MAX)));
        }
        marcador = novo;
    }

    let marcador_chars = marcador.chars().count();
    let disponivel = max_chars.saturating_sub(marcador_chars).max(2);
    let prefixo_len = (disponivel / 2).min(chars.len());
    let sufixo_len = disponivel.saturating_sub(prefixo_len).min(chars.len());
    let prefixo = prefixo_chars(texto, prefixo_len);
    let sufixo = sufixo_chars(texto, sufixo_len);
    omitidos = chars
        .len()
        .saturating_sub(prefixo.chars().count() + sufixo.chars().count());
    Some((
        format!("{prefixo}{}{sufixo}", marcador_poda(omitidos)),
        u32::try_from(omitidos).unwrap_or(u32::MAX),
    ))
}

pub fn marcador_poda(omitidos: usize) -> String {
    format!("[[akemi:poda omitidos={omitidos}]]")
}

/// Recorta um texto de resumo para `max_chars`, com marcador no fim.
pub fn limitar_chars(texto: &str, max_chars: usize) -> String {
    if texto.chars().count() <= max_chars {
        return texto.to_string();
    }
    let marca = "\n[[akemi:resumo_truncado]]";
    let marca_chars = marca.chars().count();
    if max_chars <= marca_chars {
        return prefixo_chars(texto, max_chars).to_string();
    }
    let mut saida = prefixo_chars(texto, max_chars - marca_chars).to_string();
    saida.push_str(marca);
    saida
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tipos::Papel;

    #[test]
    fn estima_por_escalares_e_nao_por_bytes() {
        let estimador = EstimadorTokens::padrao();
        // "á" tem 2 bytes e 1 char; "😀" tem 4 bytes e 1 char.
        assert_eq!(estimador.contar_texto("áááá"), 1);
        assert_eq!(estimador.contar_texto("😀😀😀😀"), 1);
        assert_eq!(estimador.contar_texto("abcd"), 1);
        assert_eq!(estimador.contar_texto("abcde"), 2);
        assert_eq!(estimador.contar_texto(""), 0);
    }

    #[test]
    fn overhead_entra_na_mensagem() {
        let estimador = EstimadorTokens::padrao();
        let msg = Mensagem::nova("1", Papel::Usuario, "abcd", 0);
        let esperado = 4 + estimador.contar_texto("Usuario") + estimador.contar_texto("abcd");
        assert_eq!(estimador.contar_mensagem(&msg), esperado);
    }

    #[test]
    fn prefixo_e_sufixo_respeitam_utf8() {
        let texto = "á😀çxyz";
        assert_eq!(prefixo_chars(texto, 2), "á😀");
        assert_eq!(sufixo_chars(texto, 2), "yz");
        assert!(prefixo_chars(texto, 2).is_char_boundary(prefixo_chars(texto, 2).len()));
    }

    #[test]
    fn poda_preserva_inicio_fim_e_nao_parte_emoji() {
        let texto = format!("{}{}{}", "á".repeat(20), "😀".repeat(40), "ç".repeat(20));
        let (podado, omitidos) = podar_inicio_fim(&texto, 64).expect("deveria podar");
        assert!(podado.starts_with('á'));
        assert!(podado.ends_with('ç'));
        assert!(podado.contains("[[akemi:poda omitidos="));
        assert!(omitidos > 0);
        assert!(podado.chars().count() <= 64);
        assert!(podado.is_char_boundary(podado.len()));
        let _ = podado.chars().count();
    }

    #[test]
    fn texto_curto_nao_poda() {
        assert!(podar_inicio_fim("oi", 10).is_none());
    }
}
