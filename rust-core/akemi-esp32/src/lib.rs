//! Lógica pura do corpo ESP32 da Akemi — sem hardware, testável no host.
//!
//! A Akemi é uma mente com muitos corpos: este crate é o corpo fino de mesa
//! (ESP32-S3 + display redondo + microfone + alto-falante + servos). A mente
//! continua no núcleo (PC/servidor); aqui só mora presença: olhos que
//! expressam estado, fila de fala, servos com limites seguros e o protocolo
//! JSON sobre WebSocket que já existe em `akemi/net/protocol.py`.
//!
//! O binário do ESP32-S3 (`src/main.rs`, feature `esp32`) liga esta lógica
//! ao Wi-Fi, ao WebSocket e aos drivers. Drivers de display/áudio ficam
//! atrás de traits ([`hardware`]) porque a placa exata ainda não foi
//! escolhida/testada — a implementação de hoje registra em log.

pub mod estado;
pub mod fila;
pub mod hardware;
pub mod protocolo;
pub mod reconexao;
pub mod servo;

/// Sentidos que este corpo anuncia no `hello`. `display` e `servo` entraram
/// no protocolo junto com este firmware (retrocompatível: corpos antigos
/// simplesmente não os anunciam).
pub const SENTIDOS: [&str; 4] = ["voz", "microfone", "display", "servo"];

/// Nome padrão do corpo no `hello` (configurável na NVS).
pub const NOME_PADRAO: &str = "Akemi de mesa";
