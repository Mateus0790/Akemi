//! Parser determinístico de frontmatter YAML simples (`chave: valor` e listas).

use crate::erro::ErroFerramentas;

/// Frontmatter extraído de um `SKILL.md`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Frontmatter {
    pub name: Option<String>,
    pub description: Option<String>,
    pub tags: Vec<String>,
    pub tools: Vec<String>,
}

/// Separa `---` YAML `---` do corpo Markdown.
pub fn separar_frontmatter(texto: &str) -> Result<(Frontmatter, String), ErroFerramentas> {
    let texto = texto.strip_prefix('\u{feff}').unwrap_or(texto);
    let texto = texto.replace("\r\n", "\n");
    let resto = texto
        .strip_prefix("---\n")
        .or_else(|| texto.strip_prefix("---\r\n"))
        .ok_or_else(|| ErroFerramentas::FrontmatterInvalido("arquivo precisa começar com ---".into()))?;

    let fim = encontrar_fechamento(resto)
        .ok_or_else(|| ErroFerramentas::FrontmatterInvalido("frontmatter sem --- de fechamento".into()))?;
    let yaml = &resto[..fim];
    let depois = &resto[fim..];
    let corpo = depois
        .strip_prefix("---\n")
        .or_else(|| depois.strip_prefix("---"))
        .unwrap_or(depois)
        .trim_start_matches('\n')
        .to_string();

    Ok((parse_yaml_simples(yaml)?, corpo))
}

fn encontrar_fechamento(resto: &str) -> Option<usize> {
    let mut offset = 0;
    for linha in resto.split_inclusive('\n') {
        let trim = linha.trim_end_matches(['\n', '\r']);
        if trim == "---" {
            return Some(offset);
        }
        offset += linha.len();
    }
    None
}

fn parse_yaml_simples(yaml: &str) -> Result<Frontmatter, ErroFerramentas> {
    let mut fm = Frontmatter::default();
    let mut lista_atual: Option<ListaCampo> = None;

    for (i, bruta) in yaml.lines().enumerate() {
        let numero = i + 1;
        if bruta.trim().is_empty() || bruta.trim_start().starts_with('#') {
            continue;
        }
        if let Some(item) = item_de_lista(bruta) {
            match lista_atual {
                Some(ListaCampo::Tags) => fm.tags.push(desquotar(item)?),
                Some(ListaCampo::Tools) => fm.tools.push(desquotar(item)?),
                None => {
                    return Err(ErroFerramentas::FrontmatterInvalido(format!(
                        "item de lista sem chave na linha {numero}"
                    )));
                }
            }
            continue;
        }

        lista_atual = None;
        let (chave, valor) = partir_chave_valor(bruta)
            .ok_or_else(|| ErroFerramentas::FrontmatterInvalido(format!("linha {numero} não é chave: valor")))?;

        match chave {
            "name" => fm.name = Some(escalar(valor, numero)?),
            "description" => fm.description = Some(escalar(valor, numero)?),
            "tags" => {
                let (itens, multilinha) = lista_ou_inicio(valor, numero)?;
                fm.tags = itens;
                if multilinha {
                    lista_atual = Some(ListaCampo::Tags);
                }
            }
            "tools" => {
                let (itens, multilinha) = lista_ou_inicio(valor, numero)?;
                fm.tools = itens;
                if multilinha {
                    lista_atual = Some(ListaCampo::Tools);
                }
            }
            outra => {
                return Err(ErroFerramentas::FrontmatterInvalido(format!(
                    "chave desconhecida '{outra}' na linha {numero}"
                )));
            }
        }
    }
    Ok(fm)
}

#[derive(Clone, Copy)]
enum ListaCampo {
    Tags,
    Tools,
}

fn item_de_lista(linha: &str) -> Option<&str> {
    let trim = linha.trim_start();
    trim.strip_prefix("- ")
        .map(str::trim)
        .or_else(|| if trim == "-" { Some("") } else { None })
}

fn partir_chave_valor(linha: &str) -> Option<(&str, &str)> {
    if linha.starts_with(' ') || linha.starts_with('\t') {
        return None;
    }
    let (chave, valor) = linha.split_once(':')?;
    let chave = chave.trim();
    if chave.is_empty() || chave.contains(' ') {
        return None;
    }
    Some((chave, valor.trim()))
}

fn escalar(valor: &str, linha: usize) -> Result<String, ErroFerramentas> {
    if valor.is_empty() {
        return Err(ErroFerramentas::FrontmatterInvalido(format!(
            "valor vazio na linha {linha}"
        )));
    }
    desquotar(valor)
}

fn lista_ou_inicio(valor: &str, linha: usize) -> Result<(Vec<String>, bool), ErroFerramentas> {
    if valor.is_empty() {
        return Ok((Vec::new(), true));
    }
    if valor.starts_with('[') {
        return Ok((parse_lista_inline(valor, linha)?, false));
    }
    Ok((vec![desquotar(valor)?], false))
}

fn parse_lista_inline(valor: &str, linha: usize) -> Result<Vec<String>, ErroFerramentas> {
    let interno = valor
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .ok_or_else(|| ErroFerramentas::FrontmatterInvalido(format!("lista mal fechada na linha {linha}")))?;
    if interno.trim().is_empty() {
        return Ok(Vec::new());
    }
    let mut itens = Vec::new();
    for parte in split_virgulas(interno) {
        let item = parte.trim();
        if item.is_empty() {
            return Err(ErroFerramentas::FrontmatterInvalido(format!(
                "item vazio na lista da linha {linha}"
            )));
        }
        itens.push(desquotar(item)?);
    }
    Ok(itens)
}

fn split_virgulas(texto: &str) -> Vec<&str> {
    let mut partes = Vec::new();
    let mut inicio = 0;
    let mut aspas: Option<char> = None;
    for (i, c) in texto.char_indices() {
        match (aspas, c) {
            (None, '"' | '\'') => aspas = Some(c),
            (Some(q), c) if c == q => aspas = None,
            (None, ',') => {
                partes.push(&texto[inicio..i]);
                inicio = i + 1;
            }
            _ => {}
        }
    }
    partes.push(&texto[inicio..]);
    partes
}

fn desquotar(valor: &str) -> Result<String, ErroFerramentas> {
    let valor = valor.trim();
    if valor.len() >= 2 {
        let bytes = valor.as_bytes();
        let aspas = bytes[0];
        if (aspas == b'"' || aspas == b'\'') && bytes[bytes.len() - 1] == aspas {
            return Ok(valor[1..valor.len() - 1].to_string());
        }
        if aspas == b'"' || aspas == b'\'' {
            return Err(ErroFerramentas::FrontmatterInvalido(format!(
                "aspas não fechadas em {valor}"
            )));
        }
    }
    Ok(valor.to_string())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn parse_inline_e_corpo() {
        let texto = "---\nname: clima\ndescription: diz o tempo\ntags: [tempo, casa]\ntools: [hora, clima]\n---\n# Clima\n\nPergunte a cidade.\n";
        let (fm, corpo) = separar_frontmatter(texto).unwrap();
        assert_eq!(fm.name.as_deref(), Some("clima"));
        assert_eq!(fm.description.as_deref(), Some("diz o tempo"));
        assert_eq!(fm.tags, vec!["tempo", "casa"]);
        assert_eq!(fm.tools, vec!["hora", "clima"]);
        assert!(corpo.starts_with("# Clima"));
    }

    #[test]
    fn parse_lista_multilinha_e_aspas() {
        let texto = "---\nname: notas\ndescription: \"guarda: texto\"\ntags:\n  - a\n  - b\ntools:\n  - guardar_fato\n---\ncorpo\n";
        let (fm, corpo) = separar_frontmatter(texto).unwrap();
        assert_eq!(fm.description.as_deref(), Some("guarda: texto"));
        assert_eq!(fm.tags, vec!["a", "b"]);
        assert_eq!(fm.tools, vec!["guardar_fato"]);
        assert_eq!(corpo, "corpo\n");
    }

    #[test]
    fn recusa_sem_cerca_e_chave_estranha() {
        assert!(separar_frontmatter("name: x\n").is_err());
        let ruim = "---\nname: x\ndescription: y\nfoo: 1\n---\n";
        assert!(separar_frontmatter(ruim).is_err());
    }
}
