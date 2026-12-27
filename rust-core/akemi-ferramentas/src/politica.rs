//! Política de autorização por nível de confiança (`Trust`) e corpo.

use std::collections::BTreeSet;

use crate::tipos::{DecisaoExecucao, DefinicaoFerramenta, NivelRisco, PoliticaTrustedAltoRisco, Trust};

/// Avalia se uma origem pode executar uma ferramenta em um corpo.
///
/// Regras inegociáveis:
/// - `Trust::Public` nunca executa `Escrita`, `Destrutiva` ou `Sistema`.
/// - `Trust::System` (nível confiável / Trusted) lê à vontade, confirma
///   escrita e, no alto risco, no máximo pede confirmação.
/// - `Trust::Owner` confirma destrutiva, sistema e o que pede confirmação,
///   salvo allowlist explícita.
/// - Corpo fora de `corpos_permitidos` é sempre negado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PoliticaExecucao {
    /// Libera ferramentas `Leitura` para `Trust::Public`.
    pub permitir_leitura_publica: bool,
    /// Nomes de leitura pública. Vazio + flag ligada = qualquer `Leitura`.
    pub leituras_publicas: BTreeSet<String>,
    /// `Trust::System` em `Destrutiva`: negar (padrão) ou exigir confirmação.
    pub trusted_destrutiva: PoliticaTrustedAltoRisco,
    /// `Trust::System` em `Sistema`: negar (padrão) ou exigir confirmação.
    pub trusted_sistema: PoliticaTrustedAltoRisco,
    /// Ferramentas que o dono executa sem confirmação, mesmo de alto risco.
    pub allowlist_owner: BTreeSet<String>,
}

impl Default for PoliticaExecucao {
    fn default() -> Self {
        Self {
            permitir_leitura_publica: false,
            leituras_publicas: BTreeSet::new(),
            trusted_destrutiva: PoliticaTrustedAltoRisco::Negar,
            trusted_sistema: PoliticaTrustedAltoRisco::Negar,
            allowlist_owner: BTreeSet::new(),
        }
    }
}

impl PoliticaExecucao {
    pub fn nova() -> Self {
        Self::default()
    }

    pub fn com_leitura_publica(mut self, permitir: bool) -> Self {
        self.permitir_leitura_publica = permitir;
        self
    }

    pub fn liberar_leitura_publica(mut self, nome: impl Into<String>) -> Self {
        self.leituras_publicas.insert(nome.into());
        self.permitir_leitura_publica = true;
        self
    }

    pub fn trusted_pode_confirmar_destrutiva(mut self) -> Self {
        self.trusted_destrutiva = PoliticaTrustedAltoRisco::ExigirConfirmacao;
        self
    }

    pub fn trusted_pode_confirmar_sistema(mut self) -> Self {
        self.trusted_sistema = PoliticaTrustedAltoRisco::ExigirConfirmacao;
        self
    }

    pub fn permitir_owner_sem_confirmar(mut self, nome: impl Into<String>) -> Self {
        self.allowlist_owner.insert(nome.into());
        self
    }

    /// Decide `(ferramenta, origem, corpo)`.
    pub fn avaliar(&self, ferramenta: &DefinicaoFerramenta, origem: Trust, corpo: &str) -> DecisaoExecucao {
        if !ferramenta.corpo_autorizado(corpo) {
            return DecisaoExecucao::Negar {
                motivo: format!(
                    "corpo {corpo} não pode executar {} (permitidos: {})",
                    ferramenta.nome,
                    ferramenta.corpos_permitidos.join(", ")
                ),
            };
        }

        match origem {
            Trust::Public => self.avaliar_publico(ferramenta),
            Trust::System => self.avaliar_trusted(ferramenta),
            Trust::Owner => self.avaliar_owner(ferramenta),
        }
    }

    fn avaliar_publico(&self, ferramenta: &DefinicaoFerramenta) -> DecisaoExecucao {
        if !ferramenta.risco.e_leitura() {
            return DecisaoExecucao::Negar {
                motivo: format!(
                    "origem pública nunca executa ferramenta {} ({})",
                    ferramenta.nome,
                    ferramenta.risco.as_str()
                ),
            };
        }
        if ferramenta.requer_confirmacao {
            return DecisaoExecucao::Negar {
                motivo: format!("origem pública não confirma ferramenta {}", ferramenta.nome),
            };
        }
        if !self.leitura_publica_liberada(&ferramenta.nome) {
            return DecisaoExecucao::Negar {
                motivo: format!("leitura {} não está liberada para origem pública", ferramenta.nome),
            };
        }
        DecisaoExecucao::Permitir
    }

    fn leitura_publica_liberada(&self, nome: &str) -> bool {
        if !self.permitir_leitura_publica {
            return false;
        }
        self.leituras_publicas.is_empty() || self.leituras_publicas.contains(nome)
    }

    fn avaliar_trusted(&self, ferramenta: &DefinicaoFerramenta) -> DecisaoExecucao {
        match ferramenta.risco {
            NivelRisco::Leitura => {
                if ferramenta.requer_confirmacao {
                    DecisaoExecucao::ExigirConfirmacao {
                        motivo: format!("leitura {} pede confirmação", ferramenta.nome),
                    }
                } else {
                    DecisaoExecucao::Permitir
                }
            }
            NivelRisco::Escrita => DecisaoExecucao::ExigirConfirmacao {
                motivo: format!("escrita {} exige confirmação para origem confiável", ferramenta.nome),
            },
            NivelRisco::Destrutiva => match self.trusted_destrutiva {
                PoliticaTrustedAltoRisco::Negar => DecisaoExecucao::Negar {
                    motivo: format!("origem confiável não executa ferramenta destrutiva {}", ferramenta.nome),
                },
                PoliticaTrustedAltoRisco::ExigirConfirmacao => DecisaoExecucao::ExigirConfirmacao {
                    motivo: format!("ferramenta destrutiva {} exige confirmação", ferramenta.nome),
                },
            },
            NivelRisco::Sistema => match self.trusted_sistema {
                PoliticaTrustedAltoRisco::Negar => DecisaoExecucao::Negar {
                    motivo: format!("origem confiável não executa ferramenta de sistema {}", ferramenta.nome),
                },
                PoliticaTrustedAltoRisco::ExigirConfirmacao => DecisaoExecucao::ExigirConfirmacao {
                    motivo: format!("ferramenta de sistema {} exige confirmação", ferramenta.nome),
                },
            },
        }
    }

    fn avaliar_owner(&self, ferramenta: &DefinicaoFerramenta) -> DecisaoExecucao {
        let na_allowlist = self.allowlist_owner.contains(&ferramenta.nome);
        let precisa_confirmar = ferramenta.risco.e_destrutiva_ou_sistema() || ferramenta.requer_confirmacao;
        if precisa_confirmar && !na_allowlist {
            return DecisaoExecucao::ExigirConfirmacao {
                motivo: if ferramenta.risco.e_destrutiva_ou_sistema() {
                    format!(
                        "dono precisa confirmar {} ({})",
                        ferramenta.nome,
                        ferramenta.risco.as_str()
                    )
                } else {
                    format!("dono precisa confirmar {}", ferramenta.nome)
                },
            };
        }
        DecisaoExecucao::Permitir
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    fn def(nome: &str, risco: NivelRisco, confirmar: bool, corpos: &[&str]) -> DefinicaoFerramenta {
        DefinicaoFerramenta {
            nome: nome.into(),
            descricao: nome.into(),
            risco,
            parametros_obrigatorios: vec![],
            schema_json: json!({}),
            requer_confirmacao: confirmar,
            corpos_permitidos: corpos.iter().map(|s| (*s).to_string()).collect(),
        }
    }

    #[test]
    fn publico_nunca_escreve_mesmo_com_confirmacao() {
        let politica = PoliticaExecucao::nova().com_leitura_publica(true);
        for risco in [NivelRisco::Escrita, NivelRisco::Destrutiva, NivelRisco::Sistema] {
            let f = def("acao", risco, true, &[]);
            let d = politica.avaliar(&f, Trust::Public, "pc");
            assert!(d.e_negacao(), "{risco:?} deveria negar: {d:?}");
        }
    }

    #[test]
    fn publico_so_le_se_liberado() {
        let leitura = def("hora", NivelRisco::Leitura, false, &[]);
        let fechada = PoliticaExecucao::nova();
        assert!(fechada.avaliar(&leitura, Trust::Public, "pc").e_negacao());

        let aberta = PoliticaExecucao::nova().com_leitura_publica(true);
        assert_eq!(aberta.avaliar(&leitura, Trust::Public, "pc"), DecisaoExecucao::Permitir);

        let so_hora = PoliticaExecucao::nova().liberar_leitura_publica("hora");
        assert_eq!(
            so_hora.avaliar(&leitura, Trust::Public, "pc"),
            DecisaoExecucao::Permitir
        );
        let clima = def("clima", NivelRisco::Leitura, false, &[]);
        assert!(so_hora.avaliar(&clima, Trust::Public, "pc").e_negacao());
    }

    #[test]
    fn trusted_le_confirma_escrita_e_nega_alto_risco() {
        let politica = PoliticaExecucao::nova();
        let leitura = def("hora", NivelRisco::Leitura, false, &[]);
        assert_eq!(
            politica.avaliar(&leitura, Trust::System, "pc"),
            DecisaoExecucao::Permitir
        );

        let escrita = def("anotar", NivelRisco::Escrita, false, &[]);
        assert!(matches!(
            politica.avaliar(&escrita, Trust::System, "pc"),
            DecisaoExecucao::ExigirConfirmacao { .. }
        ));

        let destrutiva = def("apagar", NivelRisco::Destrutiva, false, &[]);
        assert!(politica.avaliar(&destrutiva, Trust::System, "pc").e_negacao());
        let sistema = def("desligar", NivelRisco::Sistema, false, &[]);
        assert!(politica.avaliar(&sistema, Trust::System, "pc").e_negacao());

        let frouxa = PoliticaExecucao::nova()
            .trusted_pode_confirmar_destrutiva()
            .trusted_pode_confirmar_sistema();
        assert!(matches!(
            frouxa.avaliar(&destrutiva, Trust::System, "pc"),
            DecisaoExecucao::ExigirConfirmacao { .. }
        ));
        assert!(matches!(
            frouxa.avaliar(&sistema, Trust::System, "pc"),
            DecisaoExecucao::ExigirConfirmacao { .. }
        ));
        assert!(!frouxa.avaliar(&destrutiva, Trust::System, "pc").e_permitir());
    }

    #[test]
    fn owner_confirma_alto_risco_salvo_allowlist() {
        let politica = PoliticaExecucao::nova();
        let leitura = def("hora", NivelRisco::Leitura, false, &[]);
        assert_eq!(
            politica.avaliar(&leitura, Trust::Owner, "pc"),
            DecisaoExecucao::Permitir
        );

        let escrita = def("anotar", NivelRisco::Escrita, false, &[]);
        assert_eq!(
            politica.avaliar(&escrita, Trust::Owner, "pc"),
            DecisaoExecucao::Permitir
        );

        let pede = def("enviar", NivelRisco::Escrita, true, &[]);
        assert!(matches!(
            politica.avaliar(&pede, Trust::Owner, "pc"),
            DecisaoExecucao::ExigirConfirmacao { .. }
        ));

        let destrutiva = def("apagar", NivelRisco::Destrutiva, false, &[]);
        assert!(matches!(
            politica.avaliar(&destrutiva, Trust::Owner, "pc"),
            DecisaoExecucao::ExigirConfirmacao { .. }
        ));

        let livre = PoliticaExecucao::nova().permitir_owner_sem_confirmar("apagar");
        assert_eq!(
            livre.avaliar(&destrutiva, Trust::Owner, "pc"),
            DecisaoExecucao::Permitir
        );
    }

    #[test]
    fn corpo_errado_sempre_nega() {
        let politica = PoliticaExecucao::nova().com_leitura_publica(true);
        let pc = def("abrir_pc", NivelRisco::Leitura, false, &["pc"]);
        assert!(politica.avaliar(&pc, Trust::Owner, "esp32").e_negacao());
        assert!(politica.avaliar(&pc, Trust::System, "esp32").e_negacao());
        assert!(politica.avaliar(&pc, Trust::Public, "esp32").e_negacao());
        assert_eq!(politica.avaliar(&pc, Trust::Owner, "pc"), DecisaoExecucao::Permitir);
    }
}
