//! Wizard de primeira vez: configura a Akemi sem editar `.env` na mão.
//!
//! Roda só quando falta configuração (sem `.env`, ou chave ainda com o valor
//! de exemplo do `.env.example`). Pergunta o nome e o caminho do cérebro —
//! sem chave (echo/demo), Ollama local detectado ou chave de API testada na
//! hora — e grava um `.env` mínimo, com o `AKEMI_TOKEN` gerado sozinho.
//!
//! Código novo em Rust (regra do projeto); o console Python só detecta a
//! falta de configuração e chama este binário.

use std::collections::BTreeMap;
use std::io::{BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Linhas que o wizard gerencia: ao regravar, as antigas saem e as demais
/// linhas do `.env` da pessoa ficam como estão.
const GERENCIADAS: &[&str] = &[
    "OWNER_NAME",
    "BRAIN_PROVIDER",
    "FAST_MODEL",
    "DEEP_MODEL",
    "NVIDIA_API_KEY",
    "OPENAI_API_KEY",
    "ANTHROPIC_API_KEY",
    "OLLAMA_BASE_URL",
    "AKEMI_TOKEN",
];

struct Nuvem {
    provedor: &'static str,
    var_chave: &'static str,
    url_teste: &'static str,
    modelo_rapido: &'static str,
    modelo_profundo: &'static str,
}

const NUVENS: &[Nuvem] = &[
    Nuvem {
        provedor: "nim",
        var_chave: "NVIDIA_API_KEY",
        url_teste: "https://integrate.api.nvidia.com/v1/models",
        modelo_rapido: "nvidia/ising-calibration-1.5-31b",
        modelo_profundo: "openai/gpt-oss-20b",
    },
    Nuvem {
        provedor: "openai",
        var_chave: "OPENAI_API_KEY",
        url_teste: "https://api.openai.com/v1/models",
        modelo_rapido: "gpt-4o-mini",
        modelo_profundo: "gpt-4o",
    },
    Nuvem {
        provedor: "anthropic",
        var_chave: "ANTHROPIC_API_KEY",
        url_teste: "https://api.anthropic.com/v1/models",
        modelo_rapido: "claude-haiku-4-5",
        modelo_profundo: "claude-haiku-4-5",
    },
];

/// True se o valor está vazio ou ainda é o exemplo do `.env.example`.
pub fn eh_placeholder(valor: &str) -> bool {
    let texto = valor.trim().trim_matches(|c| c == '"' || c == '\'');
    if texto.is_empty() {
        return true;
    }
    let baixo = texto.to_lowercase();
    [
        "troque",
        "coloque",
        "your-",
        "your_",
        "your ",
        "sua-chave",
        "sua_chave",
        "sua chave",
        "placeholder",
        "exemplo",
        "example",
        "xxxx",
        "...",
    ]
    .iter()
    .any(|marcador| baixo.contains(marcador))
}

/// Lê KEY=VALUE de um `.env` simples (sem expandir variáveis).
pub fn ler_env(caminho: &Path) -> BTreeMap<String, String> {
    let mut valores = BTreeMap::new();
    let Ok(conteudo) = std::fs::read_to_string(caminho) else {
        return valores;
    };
    for linha in conteudo.lines() {
        let linha = linha.trim();
        if linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        if let Some((chave, valor)) = linha.split_once('=') {
            valores.insert(
                chave.trim().to_string(),
                valor.trim().trim_matches(|c| c == '"' || c == '\'').to_string(),
            );
        }
    }
    valores
}

/// True quando a Akemi ainda não tem cérebro configurado.
///
/// Configuração válida pode vir do `.env` ou de variável de ambiente.
/// Provider local/offline (echo, ollama, llamacpp) não precisa de chave;
/// provider de nuvem com chave vazia ou placeholder precisa do wizard.
pub fn precisa_configurar(caminho: &Path, ambiente: &dyn Fn(&str) -> Option<String>) -> bool {
    let arquivo = ler_env(caminho);
    let pegar = |chave: &str| {
        ambiente(chave)
            .filter(|v| !v.is_empty())
            .or_else(|| arquivo.get(chave).cloned())
            .unwrap_or_default()
    };
    let provedor = {
        let bruto = pegar("BRAIN_PROVIDER");
        if bruto.trim().is_empty() {
            "nim".to_string()
        } else {
            bruto.trim().to_lowercase()
        }
    };
    match NUVENS.iter().find(|n| n.provedor == provedor) {
        None => false, // echo/ollama/llamacpp: nada a configurar
        Some(nuvem) => eh_placeholder(&pegar(nuvem.var_chave)),
    }
}

/// Rede injetável: em produção é o ureq; nos testes, um dublê.
pub trait Rede {
    /// GET JSON; devolve (status, corpo) ou Err em falha de conexão.
    #[allow(clippy::result_unit_err)]
    fn get_json(
        &self,
        url: &str,
        cabecalhos: &[(&str, &str)],
        timeout: Duration,
    ) -> Result<(u16, Option<serde_json::Value>), ()>;
}

pub struct RedeReal;

impl Rede for RedeReal {
    fn get_json(
        &self,
        url: &str,
        cabecalhos: &[(&str, &str)],
        timeout: Duration,
    ) -> Result<(u16, Option<serde_json::Value>), ()> {
        let agente = ureq::AgentBuilder::new().timeout(timeout).build();
        let mut pedido = agente.get(url);
        for (nome, valor) in cabecalhos {
            pedido = pedido.set(nome, valor);
        }
        match pedido.call() {
            Ok(resposta) => {
                let status = resposta.status();
                Ok((status, resposta.into_json().ok()))
            }
            Err(ureq::Error::Status(status, _)) => Ok((status, None)),
            Err(_) => Err(()),
        }
    }
}

/// Modelos de conversa do Ollama local; vazio se ele não responder.
pub fn detectar_ollama(rede: &dyn Rede, base: &str) -> Vec<String> {
    let url = format!("{}/api/tags", base.trim_end_matches('/'));
    let Ok((200, Some(corpo))) = rede.get_json(&url, &[], Duration::from_secs(2)) else {
        return Vec::new();
    };
    let Some(modelos) = corpo.get("models").and_then(|m| m.as_array()) else {
        return Vec::new();
    };
    modelos
        .iter()
        .filter_map(|m| m.get("name").and_then(|n| n.as_str()))
        // Modelo só de embedding não conversa; fora da lista de escolha.
        .filter(|nome| !nome.is_empty() && !nome.to_lowercase().contains("embed"))
        .map(str::to_string)
        .collect()
}

/// Teste real da chave (lista modelos). Erro sempre em pt-BR, sem a chave.
pub(crate) fn testar_chave(rede: &dyn Rede, nuvem: &Nuvem, chave: &str) -> (bool, String) {
    let autorizacao = format!("Bearer {chave}");
    let cabecalhos: Vec<(&str, &str)> = if nuvem.provedor == "anthropic" {
        vec![("x-api-key", chave), ("anthropic-version", "2023-06-01")]
    } else {
        vec![("Authorization", autorizacao.as_str())]
    };
    match rede.get_json(nuvem.url_teste, &cabecalhos, Duration::from_secs(10)) {
        Err(()) => (
            false,
            "Não consegui falar com o provedor (sem internet?). Confira a conexão e tente de novo.".into(),
        ),
        Ok((200, _)) => (true, "Chave aceita.".into()),
        Ok((401 | 403, _)) => (
            false,
            "Essa chave foi recusada pelo provedor. Confira se copiou inteira, sem espaços.".into(),
        ),
        Ok((status, _)) => (
            false,
            format!("O provedor respondeu com erro ({status}). Tente de novo em instantes."),
        ),
    }
}

fn citar(valor: &str) -> String {
    if valor.chars().any(|c| c.is_whitespace() || "#\"'".contains(c)) {
        format!("\"{valor}\"")
    } else {
        valor.to_string()
    }
}

/// Grava as linhas do wizard preservando o resto do `.env` existente.
/// `valores` mantém a ordem de inserção (nome primeiro, token por último).
pub fn gravar_env(caminho: &Path, valores: &[(String, String)]) -> std::io::Result<()> {
    let mut mantidas: Vec<String> = Vec::new();
    if let Ok(conteudo) = std::fs::read_to_string(caminho) {
        for linha in conteudo.lines() {
            let chave = if linha.contains('=') && !linha.trim_start().starts_with('#') {
                linha.split('=').next().unwrap_or("").trim()
            } else {
                ""
            };
            if !GERENCIADAS.contains(&chave) {
                mantidas.push(linha.to_string());
            }
        }
    }
    let mut linhas: Vec<String> = valores.iter().map(|(k, v)| format!("{k}={}", citar(v))).collect();
    linhas.extend(mantidas);
    let texto = linhas.join("\n");
    std::fs::write(caminho, format!("{}\n", texto.trim_end_matches('\n')))
}

/// Conversa injetável do wizard (terminal real ou roteiro de teste).
pub trait Conversa {
    fn dizer(&mut self, texto: &str);
    /// Pergunta e devolve a resposta; None = EOF/interrupção.
    fn perguntar(&mut self, pergunta: &str) -> Option<String>;
}

pub struct Terminal {
    entrada: std::io::Stdin,
}

impl Terminal {
    pub fn novo() -> Self {
        Terminal {
            entrada: std::io::stdin(),
        }
    }
}

impl Conversa for Terminal {
    fn dizer(&mut self, texto: &str) {
        println!("{texto}");
    }
    fn perguntar(&mut self, pergunta: &str) -> Option<String> {
        print!("{pergunta}");
        let _ = std::io::stdout().flush();
        let mut linha = String::new();
        match self.entrada.lock().read_line(&mut linha) {
            Ok(0) | Err(_) => None,
            Ok(_) => Some(linha.trim_end_matches(['\r', '\n']).to_string()),
        }
    }
}

/// Pergunta nome + caminho, grava o `.env` mínimo e devolve o que gravou.
/// None se a pessoa interrompeu (EOF) antes de terminar.
pub fn executar_wizard(
    caminho: &Path,
    conversa: &mut dyn Conversa,
    rede: &dyn Rede,
    gerar_token: &dyn Fn() -> String,
) -> Option<Vec<(String, String)>> {
    conversa.dizer("Oi! Sou a Akemi. Primeira vez por aqui — vamos configurar em menos de um minuto.");
    let nome_bruto = conversa.perguntar("Como posso te chamar? ")?;
    let nome = if nome_bruto.trim().is_empty() {
        "você".to_string()
    } else {
        nome_bruto.trim().to_string()
    };

    let mut valores: Vec<(String, String)> = vec![("OWNER_NAME".into(), nome.clone())];
    'escolha: loop {
        conversa.dizer("\nComo você quer que eu pense?");
        conversa.dizer("  1) Sem chave, só pra conhecer (modo demo, offline)");
        conversa.dizer("  2) Ollama neste computador (local, sem custo por uso)");
        conversa.dizer("  3) Chave de API na nuvem (NVIDIA NIM, OpenAI ou Anthropic)");
        match conversa.perguntar("Escolha 1, 2 ou 3: ")?.trim() {
            "1" => {
                valores.push(("BRAIN_PROVIDER".into(), "echo".into()));
                break 'escolha;
            }
            "2" => {
                let modelos = detectar_ollama(rede, "http://localhost:11434");
                if modelos.is_empty() {
                    conversa.dizer(
                        "Não achei o Ollama rodando neste computador. \
                         Instale em ollama.com, baixe um modelo (ollama pull qwen2.5:7b) \
                         e escolha de novo — ou pegue outro caminho por enquanto.",
                    );
                    continue 'escolha;
                }
                let mut modelo = modelos[0].clone();
                if modelos.len() > 1 {
                    conversa.dizer(&format!("Modelos que achei: {}", modelos.join(", ")));
                    let escolhido = conversa.perguntar(&format!("Qual usar? [Enter = {modelo}] "))?;
                    if modelos.contains(&escolhido.trim().to_string()) {
                        modelo = escolhido.trim().to_string();
                    }
                }
                valores.push(("BRAIN_PROVIDER".into(), "ollama".into()));
                valores.push(("FAST_MODEL".into(), modelo.clone()));
                valores.push(("DEEP_MODEL".into(), modelo));
                valores.push(("OLLAMA_BASE_URL".into(), "http://localhost:11434/v1".into()));
                break 'escolha;
            }
            "3" => {
                let nuvem = loop {
                    conversa.dizer("  1) NVIDIA NIM   2) OpenAI   3) Anthropic (Claude)");
                    match conversa.perguntar("Qual provedor? ")?.trim() {
                        "1" => break &NUVENS[0],
                        "2" => break &NUVENS[1],
                        "3" => break &NUVENS[2],
                        _ => conversa.dizer("Não entendi — digite 1, 2 ou 3."),
                    }
                };
                for _ in 0..3 {
                    let chave = conversa.perguntar("Cole a sua chave de API: ")?.trim().to_string();
                    if eh_placeholder(&chave) {
                        conversa.dizer(
                            "Isso parece um exemplo, não uma chave de verdade. \
                             Cole a chave que o provedor te deu.",
                        );
                        continue;
                    }
                    conversa.dizer("Testando a chave...");
                    let (ok, mensagem) = testar_chave(rede, nuvem, &chave);
                    conversa.dizer(&mensagem);
                    if ok {
                        valores.push(("BRAIN_PROVIDER".into(), nuvem.provedor.into()));
                        valores.push(("FAST_MODEL".into(), nuvem.modelo_rapido.into()));
                        valores.push(("DEEP_MODEL".into(), nuvem.modelo_profundo.into()));
                        valores.push((nuvem.var_chave.into(), chave));
                        break 'escolha;
                    }
                }
                conversa.dizer("Sem problema: escolha outro caminho por enquanto; dá pra trocar depois.");
            }
            _ => conversa.dizer("Não entendi — digite 1, 2 ou 3."),
        }
    }

    valores.push(("AKEMI_TOKEN".into(), gerar_token()));
    if gravar_env(caminho, &valores).is_err() {
        conversa.dizer(&format!(
            "Não consegui gravar em {}. Confira a permissão da pasta e abra a Akemi de novo.",
            caminho.display()
        ));
        return None;
    }
    conversa.dizer(&format!(
        "\nPronto, {nome}! Guardei a configuração em {} — você não precisa abrir esse arquivo.",
        caminho.display()
    ));
    Some(valores)
}

/// Roda o wizard se falta configuração e há terminal para conversar.
/// Devolve true se configurou agora.
pub fn talvez_configurar(caminho: &Path) -> bool {
    if !precisa_configurar(caminho, &|k| std::env::var(k).ok()) {
        return false;
    }
    if !std::io::stdin().is_terminal() {
        return false; // serviço/Docker: quem configura é quem instala
    }
    let mut terminal = Terminal::novo();
    match executar_wizard(caminho, &mut terminal, &RedeReal, &|| {
        uuid::Uuid::new_v4().simple().to_string()
    }) {
        Some(_) => true,
        None => {
            println!("\nConfiguração interrompida. Abra a Akemi de novo quando quiser continuar.");
            false
        }
    }
}

/// Ponto de entrada do binário `akemi-setup` e do `akemi configurar`.
/// Uso: `akemi-setup [pasta]` — sem pasta, usa a atual.
pub fn executar(args: &[String]) -> i32 {
    let pasta = args.first().map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    let caminho = pasta.join(".env");
    if !precisa_configurar(&caminho, &|k| std::env::var(k).ok()) {
        println!("A Akemi já está configurada ({}). Nada a fazer.", caminho.display());
        return 0;
    }
    if talvez_configurar(&caminho) {
        0
    } else {
        1
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::collections::VecDeque;

    struct Roteiro {
        respostas: VecDeque<String>,
        ditos: Vec<String>,
    }

    impl Roteiro {
        fn novo(respostas: &[&str]) -> Self {
            Roteiro {
                respostas: respostas.iter().map(|s| s.to_string()).collect(),
                ditos: Vec::new(),
            }
        }
    }

    impl Conversa for Roteiro {
        fn dizer(&mut self, texto: &str) {
            self.ditos.push(texto.to_string());
        }
        fn perguntar(&mut self, _pergunta: &str) -> Option<String> {
            self.respostas.pop_front()
        }
    }

    /// Rede dublê: responde por trecho da URL, na ordem das chamadas.
    struct RedeFalsa {
        respostas: std::cell::RefCell<VecDeque<Result<(u16, Option<serde_json::Value>), ()>>>,
    }

    impl RedeFalsa {
        fn nova(respostas: Vec<Result<(u16, Option<serde_json::Value>), ()>>) -> Self {
            RedeFalsa {
                respostas: std::cell::RefCell::new(respostas.into()),
            }
        }
    }

    impl Rede for RedeFalsa {
        fn get_json(
            &self,
            _url: &str,
            _cabecalhos: &[(&str, &str)],
            _timeout: Duration,
        ) -> Result<(u16, Option<serde_json::Value>), ()> {
            self.respostas.borrow_mut().pop_front().unwrap_or(Err(()))
        }
    }

    fn sem_ambiente(_: &str) -> Option<String> {
        None
    }

    #[test]
    fn placeholder_conta_como_vazio() {
        assert!(eh_placeholder(""));
        assert!(eh_placeholder("nvapi-TROQUE-PELA-SUA-CHAVE"));
        assert!(eh_placeholder("TROQUE-PELA-SUA-CHAVE"));
        assert!(!eh_placeholder("nvapi-abc123def456"));
    }

    #[test]
    fn precisa_configurar_com_chave_placeholder() {
        let pasta = tempfile::tempdir().unwrap();
        let env = pasta.path().join(".env");
        std::fs::write(&env, "BRAIN_PROVIDER=nim\nNVIDIA_API_KEY=nvapi-TROQUE-PELA-SUA-CHAVE\n").unwrap();
        assert!(precisa_configurar(&env, &sem_ambiente));
    }

    #[test]
    fn ja_configurado_nao_precisa() {
        let pasta = tempfile::tempdir().unwrap();
        let env = pasta.path().join(".env");
        std::fs::write(&env, "BRAIN_PROVIDER=nim\nNVIDIA_API_KEY=nvapi-abc123\n").unwrap();
        assert!(!precisa_configurar(&env, &sem_ambiente));
        std::fs::write(&env, "BRAIN_PROVIDER=echo\n").unwrap();
        assert!(!precisa_configurar(&env, &sem_ambiente));
    }

    #[test]
    fn sem_chave_grava_env_minimo() {
        let pasta = tempfile::tempdir().unwrap();
        let env = pasta.path().join(".env");
        let mut roteiro = Roteiro::novo(&["Ana", "1"]);
        let valores = executar_wizard(&env, &mut roteiro, &RedeFalsa::nova(vec![]), &|| "tok".into()).unwrap();
        let mapa: BTreeMap<_, _> = valores.into_iter().collect();
        assert_eq!(mapa["OWNER_NAME"], "Ana");
        assert_eq!(mapa["BRAIN_PROVIDER"], "echo");
        assert_eq!(mapa["AKEMI_TOKEN"], "tok");
        assert_eq!(ler_env(&env)["BRAIN_PROVIDER"], "echo");
    }

    #[test]
    fn ollama_detectado_ignora_embedding() {
        let pasta = tempfile::tempdir().unwrap();
        let env = pasta.path().join(".env");
        let corpo = serde_json::json!({"models": [
            {"name": "nomic-embed-text"}, {"name": "qwen2.5:7b"}
        ]});
        let rede = RedeFalsa::nova(vec![Ok((200, Some(corpo)))]);
        let mut roteiro = Roteiro::novo(&["Ana", "2"]);
        let valores = executar_wizard(&env, &mut roteiro, &rede, &|| "tok".into()).unwrap();
        let mapa: BTreeMap<_, _> = valores.into_iter().collect();
        assert_eq!(mapa["BRAIN_PROVIDER"], "ollama");
        assert_eq!(mapa["FAST_MODEL"], "qwen2.5:7b");
    }

    #[test]
    fn ollama_ausente_volta_pra_escolha() {
        let pasta = tempfile::tempdir().unwrap();
        let env = pasta.path().join(".env");
        let rede = RedeFalsa::nova(vec![Err(())]);
        let mut roteiro = Roteiro::novo(&["Ana", "2", "1"]);
        let valores = executar_wizard(&env, &mut roteiro, &rede, &|| "tok".into()).unwrap();
        let mapa: BTreeMap<_, _> = valores.into_iter().collect();
        assert_eq!(mapa["BRAIN_PROVIDER"], "echo");
        assert!(roteiro.ditos.iter().any(|d| d.contains("Não achei o Ollama")));
    }

    #[test]
    fn chave_de_nuvem_testada_e_gravada() {
        let pasta = tempfile::tempdir().unwrap();
        let env = pasta.path().join(".env");
        let rede = RedeFalsa::nova(vec![Ok((200, None))]);
        let mut roteiro = Roteiro::novo(&["Ana", "3", "2", "sk-teste123"]);
        let valores = executar_wizard(&env, &mut roteiro, &rede, &|| "tok".into()).unwrap();
        let mapa: BTreeMap<_, _> = valores.into_iter().collect();
        assert_eq!(mapa["BRAIN_PROVIDER"], "openai");
        assert_eq!(mapa["OPENAI_API_KEY"], "sk-teste123");
    }

    #[test]
    fn chave_invalida_erro_em_portugues_e_tenta_de_novo() {
        let pasta = tempfile::tempdir().unwrap();
        let env = pasta.path().join(".env");
        let rede = RedeFalsa::nova(vec![Ok((401, None)), Ok((200, None))]);
        let mut roteiro = Roteiro::novo(&["Ana", "3", "1", "nvapi-errada", "nvapi-certa123"]);
        let valores = executar_wizard(&env, &mut roteiro, &rede, &|| "tok".into()).unwrap();
        let mapa: BTreeMap<_, _> = valores.into_iter().collect();
        assert_eq!(mapa["NVIDIA_API_KEY"], "nvapi-certa123");
        assert!(roteiro.ditos.iter().any(|d| d.contains("recusada pelo provedor")));
        // A chave nunca aparece nas mensagens.
        assert!(!roteiro.ditos.iter().any(|d| d.contains("nvapi-errada")));
    }

    #[test]
    fn preserva_linhas_nao_gerenciadas() {
        let pasta = tempfile::tempdir().unwrap();
        let env = pasta.path().join(".env");
        std::fs::write(&env, "# meu comentário\nMINHA_VAR=fica\nBRAIN_PROVIDER=nim\n").unwrap();
        let mut roteiro = Roteiro::novo(&["Ana", "1"]);
        executar_wizard(&env, &mut roteiro, &RedeFalsa::nova(vec![]), &|| "tok".into()).unwrap();
        let texto = std::fs::read_to_string(&env).unwrap();
        assert!(texto.contains("# meu comentário"));
        assert!(texto.contains("MINHA_VAR=fica"));
        assert_eq!(texto.matches("BRAIN_PROVIDER=").count(), 1);
    }
}
