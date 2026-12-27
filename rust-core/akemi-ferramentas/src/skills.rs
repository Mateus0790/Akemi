//! Carregador determinístico de skills Markdown (`SKILL.md`).

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::erro::ErroFerramentas;
use crate::tipos::{nome_valido, ErroCargaSkill, RelatorioCarga, Skill};
use crate::yaml::separar_frontmatter;

/// Teto por arquivo. Skill maior que isso é recusada, sem pânico.
pub const TAMANHO_MAXIMO_SKILL: u64 = 256 * 1024;

/// Lê um diretório de skills. Arquivo inválido entra no relatório; o resto segue.
#[derive(Debug, Default, Clone)]
pub struct CarregadorSkills;

impl CarregadorSkills {
    pub fn novo() -> Self {
        Self
    }

    /// Parseia um único `SKILL.md`. O caminho precisa existir.
    pub fn parse_arquivo(&self, caminho: impl AsRef<Path>) -> Result<Skill, ErroFerramentas> {
        let caminho = caminho.as_ref();
        let meta = fs::metadata(caminho)?;
        if meta.len() > TAMANHO_MAXIMO_SKILL {
            return Err(ErroFerramentas::ArquivoGrandeDemais(caminho.display().to_string()));
        }
        let texto = fs::read_to_string(caminho)?;
        skill_de_texto(&texto, caminho)
    }

    /// Varre `raiz` em busca de `SKILL.md`. Não segue caminho que escape da raiz.
    pub fn carregar_diretorio(&self, raiz: impl AsRef<Path>) -> RelatorioCarga {
        let raiz = raiz.as_ref();
        let mut relatorio = RelatorioCarga::default();

        let raiz_canonica = match fs::canonicalize(raiz) {
            Ok(p) => p,
            Err(e) => {
                relatorio.erros.push(ErroCargaSkill {
                    caminho: raiz.display().to_string(),
                    motivo: format!("não foi possível abrir o diretório: {e}"),
                });
                return relatorio;
            }
        };

        if !raiz_canonica.is_dir() {
            relatorio.erros.push(ErroCargaSkill {
                caminho: raiz.display().to_string(),
                motivo: "caminho não é um diretório".into(),
            });
            return relatorio;
        }

        let mut arquivos = Vec::new();
        let mut visitados = HashSet::new();
        let mut pilha = HashSet::new();
        coletar_skills(
            &raiz_canonica,
            &raiz_canonica,
            &mut arquivos,
            &mut relatorio.erros,
            &mut visitados,
            &mut pilha,
        );
        arquivos.sort();

        let mut por_nome: BTreeMap<String, Skill> = BTreeMap::new();
        for caminho in arquivos {
            match self.carregar_um(&raiz_canonica, &caminho) {
                Ok(skill) => {
                    if let Some(existente) = por_nome.get(&skill.nome) {
                        relatorio.erros.push(ErroCargaSkill {
                            caminho: skill.caminho.clone(),
                            motivo: format!(
                                "colisão de nome '{}': já carregada de {}",
                                skill.nome, existente.caminho
                            ),
                        });
                    } else {
                        por_nome.insert(skill.nome.clone(), skill);
                    }
                }
                Err(e) => relatorio.erros.push(ErroCargaSkill {
                    caminho: caminho.display().to_string(),
                    motivo: e.to_string(),
                }),
            }
        }

        relatorio.skills = por_nome.into_values().collect();
        relatorio
            .erros
            .sort_by(|a, b| a.caminho.cmp(&b.caminho).then(a.motivo.cmp(&b.motivo)));
        relatorio
    }

    fn carregar_um(&self, raiz: &Path, caminho: &Path) -> Result<Skill, ErroFerramentas> {
        garantir_dentro(raiz, caminho)?;
        self.parse_arquivo(caminho)
    }
}

fn skill_de_texto(texto: &str, caminho: &Path) -> Result<Skill, ErroFerramentas> {
    let (fm, corpo) = separar_frontmatter(texto)?;
    let nome = fm
        .name
        .ok_or_else(|| ErroFerramentas::SkillInvalida("frontmatter sem name".into()))?;
    if !nome_valido(&nome) {
        return Err(ErroFerramentas::NomeInvalido(nome));
    }
    let descricao = fm
        .description
        .ok_or_else(|| ErroFerramentas::SkillInvalida("frontmatter sem description".into()))?;
    if descricao.trim().is_empty() {
        return Err(ErroFerramentas::SkillInvalida("description vazia".into()));
    }
    for tool in &fm.tools {
        if !nome_valido(tool) {
            return Err(ErroFerramentas::SkillInvalida(format!("tool inválida: {tool}")));
        }
    }
    Ok(Skill {
        nome,
        descricao,
        tags: fm.tags,
        tools: fm.tools,
        corpo,
        caminho: caminho.display().to_string(),
    })
}

fn coletar_skills(
    raiz: &Path,
    atual: &Path,
    arquivos: &mut Vec<PathBuf>,
    erros: &mut Vec<ErroCargaSkill>,
    visitados: &mut HashSet<PathBuf>,
    pilha: &mut HashSet<PathBuf>,
) {
    let atual_canon = match garantir_dentro(raiz, atual) {
        Ok(p) => p,
        Err(e) => {
            erros.push(ErroCargaSkill {
                caminho: atual.display().to_string(),
                motivo: e.to_string(),
            });
            return;
        }
    };
    if pilha.contains(&atual_canon) {
        erros.push(ErroCargaSkill {
            caminho: atual.display().to_string(),
            motivo: "ciclo de symlink".into(),
        });
        return;
    }
    if !visitados.insert(atual_canon.clone()) {
        return;
    }
    pilha.insert(atual_canon.clone());

    let entradas = match fs::read_dir(&atual_canon) {
        Ok(e) => e,
        Err(e) => {
            erros.push(ErroCargaSkill {
                caminho: atual.display().to_string(),
                motivo: format!("não foi possível ler o diretório: {e}"),
            });
            pilha.remove(&atual_canon);
            return;
        }
    };
    let mut filhos: Vec<PathBuf> = Vec::new();
    for entrada in entradas {
        match entrada {
            Ok(e) => filhos.push(e.path()),
            Err(e) => erros.push(ErroCargaSkill {
                caminho: atual.display().to_string(),
                motivo: format!("entrada ilegível: {e}"),
            }),
        }
    }
    filhos.sort();

    for filho in filhos {
        if caminho_tem_ponto_ponto(&filho) {
            erros.push(ErroCargaSkill {
                caminho: filho.display().to_string(),
                motivo: "path traversal recusado".into(),
            });
            continue;
        }
        let meta = match fs::symlink_metadata(&filho) {
            Ok(m) => m,
            Err(e) => {
                erros.push(ErroCargaSkill {
                    caminho: filho.display().to_string(),
                    motivo: format!("não foi possível ler metadados: {e}"),
                });
                continue;
            }
        };
        if meta.file_type().is_symlink() {
            match fs::canonicalize(&filho) {
                Ok(alvo) => {
                    if garantir_dentro(raiz, &alvo).is_err() {
                        erros.push(ErroCargaSkill {
                            caminho: filho.display().to_string(),
                            motivo: "symlink aponta para fora do diretório de skills".into(),
                        });
                        continue;
                    }
                    if alvo.is_dir() {
                        coletar_skills(raiz, &alvo, arquivos, erros, visitados, pilha);
                    } else if e_skill_md(&alvo) {
                        arquivos.push(alvo);
                    }
                }
                Err(e) => erros.push(ErroCargaSkill {
                    caminho: filho.display().to_string(),
                    motivo: format!("symlink inválido: {e}"),
                }),
            }
            continue;
        }
        if meta.is_dir() {
            coletar_skills(raiz, &filho, arquivos, erros, visitados, pilha);
        } else if e_skill_md(&filho) {
            arquivos.push(filho);
        }
    }
    pilha.remove(&atual_canon);
}

fn e_skill_md(caminho: &Path) -> bool {
    caminho
        .file_name()
        .and_then(|n| n.to_str())
        .map(|n| n.eq_ignore_ascii_case("SKILL.md"))
        .unwrap_or(false)
}

fn caminho_tem_ponto_ponto(caminho: &Path) -> bool {
    caminho.components().any(|c| matches!(c, Component::ParentDir))
}

fn garantir_dentro(raiz: &Path, caminho: &Path) -> Result<PathBuf, ErroFerramentas> {
    if caminho_tem_ponto_ponto(caminho) {
        return Err(ErroFerramentas::PathTraversal(caminho.display().to_string()));
    }
    let canon = fs::canonicalize(caminho).map_err(|_| ErroFerramentas::PathTraversal(caminho.display().to_string()))?;
    if canon.starts_with(raiz) {
        Ok(canon)
    } else {
        Err(ErroFerramentas::PathTraversal(caminho.display().to_string()))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Write;

    fn pasta_temp() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "akemi-skills-{}-{}",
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
        let mut f = fs::File::create(caminho).unwrap();
        f.write_all(texto.as_bytes()).unwrap();
    }

    #[test]
    fn carrega_skills_validas_em_ordem_de_nome() {
        let dir = pasta_temp();
        escrever(
            &dir,
            "zeta/SKILL.md",
            "---\nname: zeta\ndescription: ultima\ntags: [z]\ntools: [hora]\n---\nZ\n",
        );
        escrever(
            &dir,
            "alfa/SKILL.md",
            "---\nname: alfa\ndescription: primeira\n---\nA\n",
        );
        let rel = CarregadorSkills::novo().carregar_diretorio(&dir);
        assert!(rel.erros.is_empty(), "{:?}", rel.erros);
        let nomes: Vec<_> = rel.skills.iter().map(|s| s.nome.as_str()).collect();
        assert_eq!(nomes, vec!["alfa", "zeta"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn ignora_invalida_e_detecta_colisao() {
        let dir = pasta_temp();
        escrever(&dir, "a/SKILL.md", "---\nname: clima\ndescription: um\n---\nA\n");
        escrever(&dir, "b/SKILL.md", "---\nname: clima\ndescription: dois\n---\nB\n");
        escrever(&dir, "c/SKILL.md", "sem frontmatter\n");
        escrever(&dir, "d/SKILL.md", "---\nname: MAIUSCULA\ndescription: x\n---\n");
        let rel = CarregadorSkills::novo().carregar_diretorio(&dir);
        assert_eq!(rel.skills.len(), 1);
        assert_eq!(rel.skills[0].nome, "clima");
        assert!(rel.erros.len() >= 3, "{:?}", rel.erros);
        assert!(rel.erros.iter().any(|e| e.motivo.contains("colisão")));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn diretorio_inexistente_nao_entra_em_panico() {
        let rel = CarregadorSkills::novo().carregar_diretorio("caminho/que/nao/existe/akemi-skills");
        assert!(rel.skills.is_empty());
        assert_eq!(rel.erros.len(), 1);
    }

    #[test]
    fn ciclo_de_symlink_nao_estoura_e_segue() {
        let dir = pasta_temp();
        escrever(&dir, "ok/SKILL.md", "---\nname: ok\ndescription: valida\n---\ncorpo\n");
        fs::create_dir_all(dir.join("sub")).unwrap();
        if criar_symlink_dir(&dir, &dir.join("sub").join("back")).is_err() {
            let _ = fs::remove_dir_all(&dir);
            return;
        }
        let rel = CarregadorSkills::novo().carregar_diretorio(&dir);
        assert_eq!(rel.skills.len(), 1);
        assert_eq!(rel.skills[0].nome, "ok");
        assert!(rel.erros.iter().any(|e| e.motivo.contains("ciclo")), "{:?}", rel.erros);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn alias_de_symlink_nao_e_ciclo() {
        let dir = pasta_temp();
        escrever(&dir, "a/SKILL.md", "---\nname: alfa\ndescription: original\n---\nA\n");
        if criar_symlink_dir(&dir.join("a"), &dir.join("b")).is_err() {
            let _ = fs::remove_dir_all(&dir);
            return;
        }
        let rel = CarregadorSkills::novo().carregar_diretorio(&dir);
        assert_eq!(rel.skills.len(), 1);
        assert_eq!(rel.skills[0].nome, "alfa");
        assert!(rel.erros.iter().all(|e| !e.motivo.contains("ciclo")), "{:?}", rel.erros);
        let _ = fs::remove_dir_all(&dir);
    }

    fn criar_symlink_dir(alvo: &Path, link: &Path) -> std::io::Result<()> {
        #[cfg(windows)]
        {
            std::os::windows::fs::symlink_dir(alvo, link)
        }
        #[cfg(not(windows))]
        {
            std::os::unix::fs::symlink(alvo, link)
        }
    }
}
