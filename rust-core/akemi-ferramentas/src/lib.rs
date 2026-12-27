//! Registro tipado de ferramentas, skills Markdown e política de execução da Akemi.
//!
//! A origem (`Trust`) vem de quem pediu, não do texto do modelo. Conteúdo
//! público nunca dispara escrita, ação destrutiva nem ação de sistema.
//!
//! `Trust::System` é o nível confiável (`Trusted`) desta política: o mesmo
//! valor usado em [`akemi_registro`].
//!
//! ```
//! use akemi_ferramentas::{
//!     DefinicaoFerramenta, NivelRisco, PoliticaExecucao, RegistroFerramentas, Trust,
//! };
//! use serde_json::json;
//!
//! let mut registro = RegistroFerramentas::novo();
//! registro.registrar(DefinicaoFerramenta {
//!     nome: "hora".into(),
//!     descricao: "diz a hora".into(),
//!     risco: NivelRisco::Leitura,
//!     parametros_obrigatorios: vec![],
//!     schema_json: json!({"type": "object"}),
//!     requer_confirmacao: false,
//!     corpos_permitidos: vec![],
//! }).unwrap();
//!
//! registro.validar_chamada("hora", "{}").unwrap();
//! let ferramenta = registro.obter("hora").unwrap();
//! let politica = PoliticaExecucao::nova();
//! let decisao = politica.avaliar(ferramenta, Trust::Owner, "pc");
//! assert!(decisao.e_permitir());
//! ```

mod erro;
mod politica;
mod registro;
mod skills;
mod tipos;
mod yaml;

pub use crate::erro::ErroFerramentas;
pub use crate::politica::PoliticaExecucao;
pub use crate::registro::RegistroFerramentas;
pub use crate::skills::{CarregadorSkills, TAMANHO_MAXIMO_SKILL};
pub use crate::tipos::{
    nome_valido, trust_confiavel, validar_nome, DecisaoExecucao, DefinicaoFerramenta, ErroCargaSkill, NivelRisco,
    PoliticaTrustedAltoRisco, RelatorioCarga, Skill, Trust,
};
