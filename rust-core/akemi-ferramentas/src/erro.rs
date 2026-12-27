//! Erros tipados do registro de ferramentas, da política e do carregador de skills.

use thiserror::Error;

/// Falhas do crate. Nenhuma variante entra em pânico: o chamador decide o que
/// fazer com o `Result`.
#[derive(Debug, Error)]
pub enum ErroFerramentas {
    #[error("nome de ferramenta inválido: {0}")]
    NomeInvalido(String),

    #[error("ferramenta já registrada: {0}")]
    FerramentaDuplicada(String),

    #[error("ferramenta não encontrada: {0}")]
    FerramentaNaoEncontrada(String),

    #[error("argumentos precisam ser um objeto JSON")]
    ArgumentosNaoSaoObjeto,

    #[error("JSON de argumentos inválido: {0}")]
    Json(#[from] serde_json::Error),

    #[error("parâmetro obrigatório ausente: {0}")]
    ParametroObrigatorioAusente(String),

    #[error("falha de E/S: {0}")]
    Io(#[from] std::io::Error),

    #[error("caminho fora do diretório de skills: {0}")]
    PathTraversal(String),

    #[error("frontmatter inválido: {0}")]
    FrontmatterInvalido(String),

    #[error("skill inválida: {0}")]
    SkillInvalida(String),

    #[error("arquivo de skill grande demais: {0}")]
    ArquivoGrandeDemais(String),

    #[error("falha interna: {0}")]
    Interno(String),
}
