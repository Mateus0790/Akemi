//! Parser/encoder das mensagens do protocolo núcleo↔corpo.
//!
//! Mesmo formato de `akemi/net/protocol.py` (JSON sobre WebSocket, versão 1).
//! Este corpo só entende o subconjunto que faz sentido numa placa: recebe
//! `welcome`, `say`, `stop`, `paused` e `action` (só ações físicas nomeadas,
//! ver [`crate::servo`]); envia `hello`, `spoken`, `action_result` e
//! `owner_message`. Qualquer outra mensagem vira [`DoNucleo::Outra`] e é
//! ignorada sem derrubar a conexão — corpo velho não quebra com núcleo novo.
//!
//! Segurança: o corpo ESP32 **não** ganha ações de PC. `action` com nome
//! fora da lista física é recusada com `status: "denied"`, igual ao corpo
//! do PC recusa ação fora de `PC_ACTIONS`.

use serde_json::{json, Value};

pub const VERSAO: u64 = 1;
/// Mesmo teto de texto do núcleo (`MAX_TEXT` em protocol.py).
pub const MAX_TEXTO: usize = 4000;

#[derive(Debug, Clone, PartialEq)]
pub enum DoNucleo {
    Welcome { pausado: bool, dono: String },
    Say { id: i64, texto: String },
    Stop,
    Paused { pausado: bool },
    Action { id: i64, nome: String, args: Value },
    Outra,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErroProtocolo(pub &'static str);

pub fn decodificar(raw: &str) -> Result<DoNucleo, ErroProtocolo> {
    let msg: Value = serde_json::from_str(raw).map_err(|_| ErroProtocolo("JSON inválido"))?;
    let tipo = msg
        .get("type")
        .and_then(Value::as_str)
        .ok_or(ErroProtocolo("mensagem sem 'type'"))?;
    Ok(match tipo {
        "welcome" => DoNucleo::Welcome {
            pausado: msg.get("paused").and_then(Value::as_bool).unwrap_or(false),
            dono: msg
                .get("owner")
                .and_then(Value::as_str)
                .unwrap_or("")
                .chars()
                .take(40)
                .collect(),
        },
        "say" => DoNucleo::Say {
            id: msg.get("id").and_then(Value::as_i64).unwrap_or(0),
            texto: msg
                .get("text")
                .and_then(Value::as_str)
                .unwrap_or("")
                .chars()
                .take(MAX_TEXTO)
                .collect(),
        },
        "stop" => DoNucleo::Stop,
        "paused" => DoNucleo::Paused {
            pausado: msg.get("paused").and_then(Value::as_bool).unwrap_or(false),
        },
        "action" => DoNucleo::Action {
            id: msg.get("id").and_then(Value::as_i64).unwrap_or(0),
            nome: msg
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            args: msg.get("args").cloned().unwrap_or_else(|| json!({})),
        },
        _ => DoNucleo::Outra,
    })
}

pub fn hello(token: &str, nome: &str, sentidos: &[&str]) -> String {
    json!({
        "type": "hello",
        "token": token,
        "version": VERSAO,
        "corpo": { "nome": nome, "sentidos": sentidos },
    })
    .to_string()
}

pub fn spoken(id: i64, status: &str) -> String {
    json!({ "type": "spoken", "id": id, "status": status }).to_string()
}

pub fn action_result(id: i64, status: &str, detalhe: &str) -> String {
    json!({
        "type": "action_result",
        "id": id,
        "status": status,
        "detail": detalhe,
    })
    .to_string()
}

pub fn owner_message(texto: &str) -> String {
    let texto: String = texto.chars().take(MAX_TEXTO).collect();
    json!({ "type": "owner_message", "text": texto }).to_string()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn hello_tem_formato_do_nucleo() {
        let raw = hello("token-de-exemplo", "Akemi de mesa", &["voz", "display"]);
        let msg: Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(msg["type"], "hello");
        assert_eq!(msg["version"], 1);
        assert_eq!(msg["corpo"]["nome"], "Akemi de mesa");
        assert_eq!(msg["corpo"]["sentidos"][1], "display");
    }

    #[test]
    fn decodifica_mensagens_do_nucleo() {
        assert_eq!(
            decodificar(r#"{"type":"welcome","paused":true,"owner":"Mateus"}"#).unwrap(),
            DoNucleo::Welcome { pausado: true, dono: "Mateus".into() }
        );
        assert_eq!(
            decodificar(r#"{"type":"say","id":7,"text":"oi"}"#).unwrap(),
            DoNucleo::Say { id: 7, texto: "oi".into() }
        );
        assert_eq!(decodificar(r#"{"type":"stop"}"#).unwrap(), DoNucleo::Stop);
        assert_eq!(
            decodificar(r#"{"type":"paused","paused":false}"#).unwrap(),
            DoNucleo::Paused { pausado: false }
        );
        match decodificar(r#"{"type":"action","id":3,"name":"servo_mover","args":{"angulo":90}}"#)
            .unwrap()
        {
            DoNucleo::Action { id, nome, args } => {
                assert_eq!(id, 3);
                assert_eq!(nome, "servo_mover");
                assert_eq!(args["angulo"], 90);
            }
            outra => panic!("esperava Action, veio {outra:?}"),
        }
    }

    #[test]
    fn mensagem_desconhecida_nao_derruba() {
        assert_eq!(
            decodificar(r#"{"type":"evolucao","texto":"..."}"#).unwrap(),
            DoNucleo::Outra
        );
    }

    #[test]
    fn json_ruim_e_erro() {
        assert!(decodificar("não é json").is_err());
        assert!(decodificar(r#"{"sem":"type"}"#).is_err());
    }

    #[test]
    fn texto_gigante_e_cortado() {
        let grande = "a".repeat(MAX_TEXTO + 500);
        let raw = format!(r#"{{"type":"say","id":1,"text":"{grande}"}}"#);
        match decodificar(&raw).unwrap() {
            DoNucleo::Say { texto, .. } => assert_eq!(texto.chars().count(), MAX_TEXTO),
            outra => panic!("esperava Say, veio {outra:?}"),
        }
    }
}
