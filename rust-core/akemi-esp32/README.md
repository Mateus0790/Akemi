# Firmware do corpo ESP32 da Akemi

A Akemi é uma mente com muitos corpos. Este é o **corpo fino de mesa**:
um ESP32-S3 com display redondo, microfone, alto-falante e servos — olhos,
ouvidos, voz e um pescoço que mexe. A mente continua no núcleo (PC ou
servidor); a placa só tem presença. Sem assinatura, sem nuvem obrigatória:
o corpo fala com o **seu** núcleo, pelo protocolo que já existe
(`akemi/net/protocol.py`, JSON sobre WebSocket).

Inspirado no desk bot que o Grok mostrou — com a diferença que aqui o
corpo é aberto: qualquer pessoa monta o seu, troca o modelo do núcleo e
a memória continua sendo dela.

## O que funciona hoje

- **Lógica pura testada no host** (`cargo test`, 19 testes): máquina de
  estados dos olhos (idle, ouvindo, falando, pensando, dormindo, erro),
  parser/encoder do protocolo, fila de fala com `stop`, servo com ângulo
  e velocidade clampados e parada imediata, backoff de reconexão.
- **Binário ESP32-S3 escrito** (`src/main.rs`): Wi-Fi, WebSocket com
  `hello` (token da NVS), heartbeat, reconexão com backoff, tratamento de
  `welcome`/`say`/`stop`/`paused`/`action`.
- **Segurança**: nenhum segredo no código (só placeholders `TROQUE-...`);
  sem configuração na NVS a placa dorme e não tenta conectar; microfone
  ligado exige indicador visual no display (regra da visão); a única ação
  física é `servo_mover`/`servo_parar` com limites — ação de PC é negada
  sempre neste corpo.

## O que ainda NÃO funciona (honesto)

- **Não testado em hardware.** O binário foi escrito contra a API do
  esp-idf-svc 0.51, mas ainda não compilou com a toolchain Xtensa nem
  rodou numa placa. Espere ajustes de API/pinos na primeira compilação.
- **Display, voz e servo são stub de log** (`src/hardware.rs`): os drivers
  reais entram quando a placa exata estiver na mão. Pinos são TODO
  configurável — não chute pino sem o esquemático.
- **Sem áudio ainda**: o núcleo manda texto (`say`); falta o streaming de
  TTS (núcleo → PCM na placa), a captura do microfone e a wake word.
- **Sem corpo físico**: carcaça/pescoço impresso é projeto à parte.

## Por que fora do workspace do rust-core

O alvo é `xtensa-esp32s3-espidf`, com toolchain própria (espup) e
dependências do ESP-IDF que não compilam no host. Misturar no workspace
quebraria `cargo test` do painel/celular. A biblioteca de lógica pura
compila e testa no host normalmente; só o binário pede a toolchain ESP.

## Compilar e testar a lógica (sem placa)

```sh
cd rust-core/akemi-esp32
cargo test
```

## Compilar para a placa (quando ela chegar)

1. Instale a toolchain: <https://docs.esp-rs.org/book/installation/>
   (`espup install`, depois `source ~/export-esp.sh`).
2. Instale o gravador: `cargo install espflash`.
3. Compile e grave (ajuste a porta):

   ```sh
   cd rust-core/akemi-esp32
   cargo build --release --features esp32 --target xtensa-esp32s3-espidf
   espflash flash --monitor target/xtensa-esp32s3-espidf/release/akemi-esp32
   ```

## Configurar sem commitar segredo

Wi-Fi, URL do núcleo e token moram na **NVS** da placa (namespace
`akemi`), nunca no código nem no git:

| Chave NVS    | Valor                                              |
|--------------|----------------------------------------------------|
| `wifi_ssid`  | nome da sua rede Wi-Fi                             |
| `wifi_senha` | senha do Wi-Fi                                     |
| `nucleo_url` | `ws://IP-DO-NUCLEO:8765` (rede local)              |
| `token`      | o mesmo `AKEMI_TOKEN` do núcleo (16+ caracteres)   |
| `nome`       | opcional; padrão "Akemi de mesa"                   |

Hoje a gravação dessas chaves é manual (ferramenta de NVS do ESP-IDF ou
um sketch temporário) — um modo de configuração (portal cativo/AP
temporário) é o próximo passo natural. Sem configuração válida, a placa
fica dormindo e logando o que falta.

## Lista de compras sugerida

- Placa **ESP32-S3 com display touch redondo de 1,75"** e microfone +
  alto-falante onboard (estilo Waveshare ESP32-S3-Touch-LCD-1.75) — é a
  placa de referência deste firmware.
- 1–2 **servos SG90/MG90S** (pescoço: girar e inclinar) + fonte 5 V
  separada para os servos (não alimente servo pelo pino da placa).
- Bateria LiPo 3,7 V (ex.: 3000 mAh) + módulo boost 5 V, se quiser sem fio.
- Cabo USB-C de dados, jumpers, protoboard para o primeiro teste.
- Depois: carcaça impressa em 3D (o corpo físico é projeto à parte).

## Próximos passos

1. Compilar com espup e corrigir o que a API real pedir.
2. Driver do display redondo (olhos de verdade + indicador de microfone).
3. Áudio: captura do mic → núcleo; TTS do núcleo → alto-falante.
4. Wake word local e modo de configuração sem gravar NVS na mão.
5. Servo real com PWM + corpo impresso.
