//! Binário do corpo ESP32-S3 da Akemi (feature `esp32`, toolchain espup).
//!
//! Sobe o Wi-Fi, conecta no núcleo por WebSocket, manda o `hello` com o
//! token da NVS e roda o laço de presença: olhos no display (stub de log
//! até a placa chegar), fila de fala e servo com limites seguros.
//!
//! Configuração mora na NVS (namespace `akemi`), nunca no código:
//! `wifi_ssid`, `wifi_senha`, `nucleo_url` (ex.: `ws://192.168.0.10:8765`),
//! `token` (o mesmo `AKEMI_TOKEN` do núcleo, 16+ caracteres) e `nome`.
//! Sem configuração válida a placa fica dormindo e logando o que falta —
//! ela nunca tenta conectar com placeholder.
//!
//! NÃO TESTADO EM HARDWARE: escrito contra a API do esp-idf-svc 0.51,
//! ainda não compilado com a toolchain Xtensa nem rodado numa placa.
//! Ver README.md desta pasta para o que falta validar.

use std::sync::mpsc;
use std::time::{Duration, Instant};

use akemi_esp32::estado::{Evento, Olhos};
use akemi_esp32::fila::{Fala, FilaDeFala};
use akemi_esp32::hardware::{Display, ServoFisico, SomenteLog, Voz};
use akemi_esp32::protocolo::{self, DoNucleo};
use akemi_esp32::reconexao::Backoff;
use akemi_esp32::servo::{ServoSeguro, ACOES_FISICAS};
use akemi_esp32::{NOME_PADRAO, SENTIDOS};

use embedded_svc::wifi::{AuthMethod, ClientConfiguration, Configuration};
use embedded_svc::ws::FrameType;
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::log::EspLogger;
use esp_idf_svc::nvs::{EspDefaultNvsPartition, EspNvs};
use esp_idf_svc::wifi::{BlockingWifi, EspWifi};
use esp_idf_svc::ws::client::{
    EspWebSocketClient, EspWebSocketClientConfig, WebSocketEventType,
};

/// Placeholders óbvios: se a NVS estiver vazia, são estes valores e a
/// placa se recusa a conectar. Nunca coloque segredo real aqui.
mod exemplo {
    pub const WIFI_SSID: &str = "TROQUE-PELO-SEU-WIFI";
    pub const WIFI_SENHA: &str = "TROQUE-PELA-SENHA-DO-WIFI";
    pub const NUCLEO_URL: &str = "ws://TROQUE-PELO-IP-DO-NUCLEO:8765";
    pub const TOKEN: &str = "TROQUE-PELO-AKEMI-TOKEN";
}

struct Config {
    wifi_ssid: String,
    wifi_senha: String,
    nucleo_url: String,
    token: String,
    nome: String,
}

impl Config {
    fn configurada(&self) -> bool {
        !self.wifi_ssid.starts_with("TROQUE")
            && !self.nucleo_url.contains("TROQUE")
            && self.token.len() >= 16
            && !self.token.starts_with("TROQUE")
    }
}

fn ler_config(nvs: &EspNvs<esp_idf_svc::nvs::NvsDefault>) -> Config {
    let ler = |chave: &str, padrao: &str| -> String {
        let mut buf = [0u8; 128];
        match nvs.get_str(chave, &mut buf) {
            Ok(Some(valor)) if !valor.is_empty() => valor.to_string(),
            _ => padrao.to_string(),
        }
    };
    Config {
        wifi_ssid: ler("wifi_ssid", exemplo::WIFI_SSID),
        wifi_senha: ler("wifi_senha", exemplo::WIFI_SENHA),
        nucleo_url: ler("nucleo_url", exemplo::NUCLEO_URL),
        token: ler("token", exemplo::TOKEN),
        nome: ler("nome", NOME_PADRAO),
    }
}

enum DaRede {
    Conectou,
    Texto(String),
    Caiu,
}

fn main() {
    esp_idf_svc::sys::link_patches();
    EspLogger::initialize_default();
    log::info!("Akemi de mesa: corpo fino ESP32-S3 acordando");

    let peripherals = Peripherals::take().expect("periféricos");
    let sysloop = EspSystemEventLoop::take().expect("event loop");
    let nvs_particao = EspDefaultNvsPartition::take().expect("NVS");
    let nvs = EspNvs::new(nvs_particao.clone(), "akemi", true).expect("namespace akemi");
    let config = ler_config(&nvs);

    let mut olhos = Olhos::novo();
    let mut display = SomenteLog;
    let mut voz = SomenteLog;
    let mut servo_fisico = SomenteLog;
    let mut servo = ServoSeguro::padrao();
    let mut fila = FilaDeFala::nova();
    let mut backoff = Backoff::novo();
    let boot = Instant::now();

    if !config.configurada() {
        // Sem config não há corpo: dorme e diz o que falta, sem tentar
        // conectar com placeholder nem vazar nada.
        log::error!(
            "configuração incompleta na NVS (wifi_ssid, nucleo_url, token de 16+). \
             Grave os valores e reinicie — ver README do firmware."
        );
        loop {
            display.desenhar(olhos.estado(), false, false);
            std::thread::sleep(Duration::from_secs(5));
        }
    }

    // Wi-Fi (station). TODO na placa: reconectar Wi-Fi se cair no meio.
    let mut wifi = BlockingWifi::wrap(
        EspWifi::new(peripherals.modem, sysloop.clone(), Some(nvs_particao))
            .expect("Wi-Fi"),
        sysloop,
    )
    .expect("Wi-Fi bloqueante");
    wifi.set_configuration(&Configuration::Client(ClientConfiguration {
        ssid: config.wifi_ssid.as_str().try_into().expect("SSID"),
        password: config.wifi_senha.as_str().try_into().expect("senha Wi-Fi"),
        auth_method: AuthMethod::WPA2Personal,
        ..Default::default()
    }))
    .expect("configurar Wi-Fi");
    wifi.start().expect("ligar Wi-Fi");
    wifi.connect().expect("conectar Wi-Fi");
    wifi.wait_netif_up().expect("rede de pé");
    log::info!("Wi-Fi conectado: {}", config.wifi_ssid);

    loop {
        // Uma conexão com o núcleo por volta; caiu, espera com backoff.
        let (tx, rx) = mpsc::channel::<DaRede>();
        let ws_config = EspWebSocketClientConfig {
            reconnect_timeout_ms: Duration::from_millis(0),
            ..Default::default()
        };
        let cliente = EspWebSocketClient::new(
            &config.nucleo_url,
            &ws_config,
            Duration::from_secs(10),
            move |evento| {
                let mensagem = match evento {
                    Ok(ev) => match ev.event_type {
                        WebSocketEventType::Connected => Some(DaRede::Conectou),
                        WebSocketEventType::Text(texto) => {
                            Some(DaRede::Texto(texto.to_string()))
                        }
                        WebSocketEventType::Disconnected
                        | WebSocketEventType::Closed
                        | WebSocketEventType::Close(_) => Some(DaRede::Caiu),
                        _ => None,
                    },
                    Err(_) => Some(DaRede::Caiu),
                };
                if let Some(mensagem) = mensagem {
                    let _ = tx.send(mensagem);
                }
            },
        );
        let mut cliente = match cliente {
            Ok(cliente) => cliente,
            Err(erro) => {
                log::warn!("não conectou no núcleo ({erro:?}); tentando de novo");
                olhos.aplicar(Evento::Desconectou);
                std::thread::sleep(Duration::from_millis(backoff.proxima_espera_ms()));
                continue;
            }
        };

        let mut ultimo_ping = Instant::now();
        let mut ultimo_tick = Instant::now();
        let mut viva = true;
        while viva {
            match rx.recv_timeout(Duration::from_millis(50)) {
                Ok(DaRede::Conectou) => {
                    let hello = protocolo::hello(&config.token, &config.nome, &SENTIDOS);
                    if cliente.send(FrameType::Text(false), hello.as_bytes()).is_err() {
                        viva = false;
                    }
                }
                Ok(DaRede::Texto(raw)) => {
                    viva = tratar_mensagem(
                        &raw,
                        &mut cliente,
                        &mut olhos,
                        &mut fila,
                        &mut voz,
                        &mut servo,
                    );
                }
                Ok(DaRede::Caiu) => viva = false,
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => viva = false,
            }

            // Heartbeat: ping a cada 20 s para a conexão não morrer calada.
            if ultimo_ping.elapsed() >= Duration::from_secs(20) {
                ultimo_ping = Instant::now();
                if cliente.send(FrameType::Ping, &[]).is_err() {
                    viva = false;
                }
            }

            // Servo anda em passos pequenos, sempre dentro dos limites.
            let dt = ultimo_tick.elapsed().as_secs_f32();
            ultimo_tick = Instant::now();
            if servo.em_movimento() {
                let angulo = servo.avancar(dt);
                servo_fisico.escrever_angulo(angulo);
            }

            let agora_ms = boot.elapsed().as_millis() as u64;
            display.desenhar(
                olhos.estado(),
                olhos.piscando(agora_ms),
                olhos.indicador_microfone(),
            );
        }

        olhos.aplicar(Evento::Desconectou);
        for id in fila.parar_tudo() {
            log::info!("fala {id} descartada: conexão caiu");
        }
        servo.parar();
        let espera = backoff.proxima_espera_ms();
        log::warn!("conexão com o núcleo caiu; reconectando em {espera} ms");
        std::thread::sleep(Duration::from_millis(espera));
    }
}

/// Trata uma mensagem do núcleo. Devolve `false` se a conexão deve cair.
fn tratar_mensagem(
    raw: &str,
    cliente: &mut EspWebSocketClient<'_>,
    olhos: &mut Olhos,
    fila: &mut FilaDeFala,
    voz: &mut SomenteLog,
    servo: &mut ServoSeguro,
) -> bool {
    let enviar = |cliente: &mut EspWebSocketClient<'_>, texto: String| -> bool {
        cliente.send(FrameType::Text(false), texto.as_bytes()).is_ok()
    };
    match protocolo::decodificar(raw) {
        Ok(DoNucleo::Welcome { pausado, dono }) => {
            log::info!("núcleo aceitou o hello (dono: {dono}, pausado: {pausado})");
            olhos.aplicar(Evento::Conectou);
            if pausado {
                olhos.aplicar(Evento::Pausou);
            }
            true
        }
        Ok(DoNucleo::Say { id, texto }) => {
            match fila.enfileirar(Fala { id, texto }) {
                Ok(()) => {
                    // TODO áudio: hoje a "voz" é stub de log. Quando o
                    // streaming de TTS existir, falar de verdade e só
                    // então avisar `spoken`.
                    if let Some(fala) = fila.comecar_proxima().cloned() {
                        olhos.aplicar(Evento::ComecouAFalar);
                        voz.falar(&fala.texto);
                        olhos.aplicar(Evento::TerminouDeFalar);
                        if let Some(id) = fila.terminou_atual() {
                            return enviar(cliente, protocolo::spoken(id, "falado"));
                        }
                    }
                    true
                }
                Err(id) => enviar(cliente, protocolo::spoken(id, "fila_cheia")),
            }
        }
        Ok(DoNucleo::Stop) => {
            voz.parar();
            servo.parar();
            for id in fila.parar_tudo() {
                if !enviar(cliente, protocolo::spoken(id, "interrompido")) {
                    return false;
                }
            }
            olhos.aplicar(Evento::TerminouDeFalar);
            true
        }
        Ok(DoNucleo::Paused { pausado }) => {
            olhos.aplicar(if pausado { Evento::Pausou } else { Evento::Retomou });
            true
        }
        Ok(DoNucleo::Action { id, nome, args }) => {
            // Só ação física nomeada. Ação de PC aqui é negada sempre:
            // este corpo não abre programa, não mexe em arquivo, nada.
            if !ACOES_FISICAS.contains(&nome.as_str()) {
                return enviar(
                    cliente,
                    protocolo::action_result(id, "denied", "ação não permitida neste corpo"),
                );
            }
            let detalhe = if nome == "servo_mover" {
                let angulo = args.get("angulo").and_then(|v| v.as_f64()).unwrap_or(90.0) as f32;
                let velocidade =
                    args.get("velocidade").and_then(|v| v.as_f64()).unwrap_or(30.0) as f32;
                let alvo = servo.mover_para(angulo, velocidade);
                format!("servo indo para {alvo:.0}° (limitado)")
            } else {
                servo.parar();
                "servo parado".to_string()
            };
            enviar(cliente, protocolo::action_result(id, "executed", &detalhe))
        }
        Ok(DoNucleo::Outra) => true, // núcleo novo falando algo que não conhecemos
        Err(erro) => {
            log::warn!("mensagem inválida do núcleo: {}", erro.0);
            true
        }
    }
}
