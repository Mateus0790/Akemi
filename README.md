⚠️ **Privacidade e consentimento:** a Akemi pode capturar áudio do sistema e
observar conteúdo da tela. Use somente em dispositivos e contextos nos quais
você tenha autorização e pause a captura quando necessário. Nunca publique
bases de dados (`data/`), logs, transcrições, screenshots ou arquivos `.env`.

# Akemi

Agente de IA autônomo e open-source para Windows, inspirado nas IAs do Homem
de Ferro (J.A.R.V.I.S., F.R.I.D.A.Y., E.D.I.T.H.) e no Projeto Capricórnio de
*Cyberpunk: Edgerunners 2*, com a presença de uma VTuber de IA: roda em segundo plano, percebe o que acontece no
computador, conversa por voz, responde o chat da live e decide sozinha quando
vale a pena falar ou agir.

Ela não é um chatbot de pergunta e resposta. Tem **estado interno** (humor,
objetivo, tarefas, pensamentos recentes), **memória** de longo prazo e um
**filtro de atenção** que escolhe entre ignorar, observar, responder com um
modelo rápido ou pensar com um modelo grande.

Arquitetura completa: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## O que já funciona

- Barramento de eventos assíncrono com nível de confiança por origem
- Cérebro com dois modelos (rápido + profundo), respostas em streaming frase a frase
- Providers: **NVIDIA NIM**, OpenAI, Ollama, servidor llama.cpp, Anthropic (só `httpx`, sem SDKs)
- Personalidade editável (`akemi/brain/persona.yaml`)
- Estado interno persistente com humor que muda e decai
- Pensamento ocioso: ela reflete sozinha e decide se fala algo
- Memória SQLite (conversas + fatos) com busca por relevância, que prefere o mais recente entre lembranças parecidas
- **Busca por significado** (opcional, `MEMORY_EMBED_PROVIDER`): ela lembra do "Thor no veterinário" quando
  você pergunta do "cachorro". Funciona offline com Ollama (`nomic-embed-text`) e cai na busca por palavra se falhar.
  Os fatos também são escolhidos pelo assunto da conversa, não só os 15 mais novos
- **Memória que se organiza sozinha**: de tempos em tempos, o que tem mais de 7 dias vira resumos curtos
  (e fatos novos sobre você, tirados só das suas conversas com ela). Se o cérebro falhar, nada é apagado
- **Ela acompanha a sua vida**: conte um plano com data ("sexta tenho prova", "amanhã vou terminar o
  servidor") e depois ela pergunta como foi. Lembra datas importantes (aniversários), comenta quando você
  some por mais de um dia e sugere descansar se você estiver no PC de madrugada. Uma vez cada, sem cobrar (`/vida`)
- Ações com permissão: livres, com confirmação por voz, ou proibidas
- Chat da live com agrupamento, seleção, cooldown e limite (sem plataforma ligada: teste com `/chat`)
- Moderação de entrada e saída (ofensas, segredos, links, tentativas de manipulação)
- Gatilhos para comentários espontâneos (`akemi/brain/triggers.yaml`)
- Captura de áudio do sistema (WASAPI loopback) → VAD → segmentação → Whisper
- **Voz principal com Fish Audio ou ElevenLabs** (nuvem) e voz local com Kokoro/Piper (offline) de reserva
- **Apps por MCP** ([docs/MCP.md](docs/MCP.md)): ela usa as ferramentas dos mesmos servidores
  MCP do Claude Desktop, Cursor e VS Code (arquivos, navegador, GitHub...)
- **Microfone**: fale "Akemi, ..." e ela responde; interrompa falando por cima dela
- **Visão**: ela lê a tela (OCR) quando algo muda e, com um modelo de visão, entende jogos e vídeos
- Modo console para conversar sem áudio

- **Projeto Capricórnio** ([docs/CAPRICORNIO.md](docs/CAPRICORNIO.md)):
  - chip de identidade portátil e assinado (`akemi-chip`)
  - ela sabe em que corpo está e percebe quando troca
  - autoevolução independente, mas sempre leal a você (`/evolucao`, `/desfazer N`)
  - ela sabe no que foi inspirada e conta se perguntarem

- **Independência** ([docs/INDEPENDENCIA.md](docs/INDEPENDENCIA.md)):
  - cérebro reserva local (Ollama/llama.cpp): se a nuvem cair, ela troca sozinha e volta depois
  - autocura: reinicia o que quebrar (chat, voz, rotinas) e te avisa (`/saude`)
  - vontade própria: gostos, opiniões, vontades e objetivos que ela forma sozinha
  - iniciativa estilo J.A.R.V.I.S.: faz ações seguras por conta própria e te conta

- **Reconhece a sua voz** ([docs/VOZ.md](docs/VOZ.md)): `akemi --cadastrar-voz`. Outra
  pessoa no microfone conversa com ela, mas não manda nela
- **Oficina** ([docs/OFICINA.md](docs/OFICINA.md)): ela muda o próprio código e abre um
  PR para você revisar ("abre um PR para ...", `/pr`)
- **App do celular** ([docs/CELULAR.md](docs/CELULAR.md)): a mesma Akemi no
  Android, ao lado do PC. Ela responde onde você falou por último (`akemi --celular`).
  Tem também uma versão em Rust ([docs/CELULAR_RUST.md](docs/CELULAR_RUST.md)), que funciona
  até sem o PC: num servidor em casa ou na nuvem, ou sozinha no celular ([docs/SEM_PC.md](docs/SEM_PC.md))
- **Secretária nos chats** ([docs/SECRETARIA.md](docs/SECRETARIA.md)): "tô em reunião até as 15h"
  e ela responde quem te manda mensagem no WhatsApp, Telegram, Discord e Teams dizendo que você está ocupado,
  conta só o que você deixou ("pode dizer que eu chego às 19h"), anota os recados e te avisa
  na hora se for urgente. No Teams ela percebe sozinha quando você está em reunião

- **Ideias do [Capri](https://github.com/lachydotmcg/capri-desktop)** ([docs/CAPRI.md](docs/CAPRI.md)):
  - **Modo Casca** (`akemi --casca claude`): ela vira o corpo do Claude Code e do Codex
    enquanto eles trabalham e avisa quando pedem seu OK ou terminam
  - **lembretes com data** ("dia 5 de dezembro às 9h") que sobrevivem a um reinício
  - **vigia da tela**: "me avisa quando aparecer download concluído"
  - **rotinas de voz**: "quando eu disser 'modo jogo', abre o Discord e abaixa o volume"
  - **minijogos por voz**: jogo da velha, forca, pedra-papel-tesoura e adivinhação
  - **clipes pelo OBS**: "clipa isso" salva os últimos segundos da tela
  - **modo chamada**: "Akemi, entra na call" e ela fala e responde na sua call do Discord

**Ainda falta:** avatar. Um avatar de desktop já está no código (`akemi/avatar/`),
mas fica desativado por enquanto ([docs/CAPRI.md](docs/CAPRI.md#avatar-de-desktop-desativado-por-enquanto)).

## Instalação

**Sem Python:** baixe o `Akemi-windows.zip` em
[Releases](https://github.com/Mateus0790/Akemi/releases), extraia e abra o
`Akemi.exe`. Na primeira vez ele cria o `.env` ao lado dele. Detalhes, e como
usar `corpo`, `servidor` e `chip` pelo .exe: [docs/EXE.md](docs/EXE.md).

**Com Python** (para mexer no código):

Requisitos: Python 3.11+. Windows 10/11 para captura de áudio.

```powershell
git clone https://github.com/Mateus0790/Akemi.git
cd Akemi
python -m venv venv
venv\Scripts\activate
pip install -e ".[dev]"
copy .env.example .env   # coloque sua NVIDIA_API_KEY
```

> As chaves ficam só no seu `.env` local (ignorado pelo git). Nunca faça
> commit dele nem cole chave real em README, issue ou PR — nos exemplos,
> use sempre placeholders como `TROQUE-PELA-SUA-CHAVE`.

## Conversar pelo terminal

```powershell
akemi            # usa o provider do .env
akemi --echo     # sem API key, para testar o fluxo
```

Comandos no console:

| Comando | O que faz |
|---|---|
| `qualquer texto` | fala com ela como dono |
| `/chat <nick> <msg>` | simula uma mensagem do chat da live |
| `/olhar` | faz ela olhar a tela agora (com `--tela`) |
| `/tela <texto>` | simula algo visto na tela |
| `/audio <texto>` | simula algo ouvido no PC |
| `/pensar` | força um momento de pensamento |
| `/estado` | mostra humor, objetivo, tarefas, gostos e opiniões |
| `/saude` | como ela está por dentro: cérebro em uso, voz, autocura |
| `/mcp` | os apps conectados por MCP e as ferramentas de cada um ([docs/MCP.md](docs/MCP.md)) |
| `/pr <pedido>`, `/prs` | ela abre um PR no próprio código; lista os PRs dela |
| `/voz` | reconhecimento da sua voz: cadastro e quem ela ouviu |
| `analisa a pasta X` | ela lê em segundo plano e conta depois ([docs/ARQUIVOS.md](docs/ARQUIVOS.md)) |
| `/pausar`, `/voltar` | pausa/retoma a autonomia |
| `/corpo` | mostra o corpo atual e os sentidos dele |
| `/evolucao`, `/evoluir` | lista ou pede propostas de mudança nela mesma |
| `/memoria`, `/resumir` | quanto ela lembra, ou resume agora as lembranças antigas |
| `/painel` | abre o painel no navegador (funções e ajustes) |
| `/assinatura` | se ela é a Akemi oficial ou uma versão modificada |
| `/vida`, `/esquecer_combinado N` | os planos e datas seus que ela anotou, ou esquece um |
| `/desfazer N` | tira uma mudança que ela fez em si (`/aprovar`/`/rejeitar` no modo com aprovação) |
| `/chip <arquivo>` | grava a identidade dela num chip |
| `/casca` | o que o Claude Code/Codex estão fazendo ([docs/CAPRI.md](docs/CAPRI.md)) |
| `/lembretes`, `/vigias` | lembretes pendentes; o que ela está vigiando na tela |
| `/rotinas` | suas rotinas de voz |
| `/jogar <jogo>` | velha, forca, pedra ou adivinhacao (ou diga "vamos jogar forca") |
| `/chamada` | entra ou sai da call de voz ([docs/CAPRI.md](docs/CAPRI.md#modo-chamada)) |
| `/recados`, `/dm <contato> <msg>` | secretária nos chats: status e recados; simula alguém te mandando mensagem ([docs/SECRETARIA.md](docs/SECRETARIA.md)) |

## Voz

### Voz principal: Fish Audio

A voz principal da Akemi é o [Fish Audio](https://fish.audio): qualidade de
estúdio, voz feminina natural (ou a que você clonar) e o áudio começa a tocar
enquanto ainda está chegando.

```powershell
pip install -e ".[fish]"
```

No `.env`:

```
TTS_ENGINE=fish
FISH_API_KEY=sua-chave              # https://fish.audio/app/api-keys
FISH_VOICE_ID=id-da-voz             # o final do link fish.audio/m/<id>
# FISH_MODEL=s2.1-pro-free          # grátis, para testar
```

Depois é só `akemi --voz` (com `FISH_API_KEY` no `.env`, o `--voz` já escolhe
o Fish mesmo sem `TTS_ENGINE`). Escolha ou clone a voz em
[fish.audio](https://fish.audio) e copie o id do link dela para o
`FISH_VOICE_ID`. `FISH_SPEED` ajusta a velocidade e `FISH_LATENCY=normal`
troca um pouco de rapidez por qualidade.

**Voz reserva:** o Fish Audio (e o ElevenLabs) precisa de internet e de créditos. Se ele cair,
a frase sai na hora numa voz local (Kokoro ou Piper, a que você tiver
baixado; veja abaixo) e ela tenta o Fish de novo a cada minuto. Nada do que
ela ia falar se perde. `TTS_FALLBACK` escolhe a reserva (`auto`, `kokoro`,
`piper` ou `console`). `/saude` mostra se a voz principal está de pé.

### Voz na nuvem: ElevenLabs

Se preferir o [ElevenLabs](https://elevenlabs.io) (biblioteca grande de vozes,
inclusive em português, ou a sua voz clonada lá), ele funciona do mesmo jeito:
streaming, voz reserva local e autocura.

```powershell
pip install -e ".[elevenlabs]"
```

No `.env`:

```
TTS_ENGINE=elevenlabs
ELEVENLABS_API_KEY=sua-chave              # https://elevenlabs.io/app/settings/api-keys
ELEVENLABS_VOICE_ID=id-da-voz             # no site: abra a voz e "Copy voice ID"
# ELEVENLABS_MODEL=eleven_flash_v2_5      # começa a falar mais rápido (padrão: eleven_multilingual_v2)
```

A chave precisa da permissão **Text to Speech**. Diferente do Fish, o
`ELEVENLABS_VOICE_ID` é obrigatório. `ELEVENLABS_SPEED` (0.7 a 1.2) ajusta a
velocidade, e `ELEVENLABS_STABILITY`, `ELEVENLABS_SIMILARITY_BOOST` e
`ELEVENLABS_STYLE` (0 a 1) mudam o jeito da voz. O áudio sai em 24 kHz, que
funciona em todos os planos (`ELEVENLABS_SAMPLE_RATE=44100` só nos pagos mais
altos). Com as duas chaves no `.env` e sem `TTS_ENGINE`, o `--voz` escolhe o Fish.

### Voz local (Piper)

```powershell
pip install -e ".[tts]"
python -m piper.download_voices pt_BR-faber-medium --data-dir data/voices
akemi --voz
```

Para usar o Piper como voz principal, coloque `TTS_ENGINE=piper` no `.env`. Outras
vozes pt-BR: `pt_BR-cadu-medium`, `pt_BR-jeff-medium`, `pt_BR-edresson-low`
(troque também `PIPER_MODEL_PATH`). `PIPER_LENGTH_SCALE` ajusta a velocidade.

### Voz feminina (Kokoro)

O Piper só tem vozes masculinas em pt-BR. O **Kokoro** tem a `pf_dora`, também
offline e com qualidade melhor (cerca de 120 MB):

```powershell
pip install -e ".[kokoro]"
mkdir data\voices\kokoro
foreach ($f in "kokoro-v1.0.int8.onnx","voices-v1.0.bin") { curl.exe -L -o data\voices\kokoro\$f https://github.com/thewh1teagle/kokoro-onnx/releases/download/model-files-v1.0/$f }
```

No `.env`: `TTS_ENGINE=kokoro`. Depois é só `akemi --voz`. `KOKORO_SPEED`
ajusta a velocidade (0.95 deixa a fala mais calma).

O modelo int8 é pequeno, mas soa um pouco áspero. Para uma voz mais suave,
baixe também `kokoro-v1.0.fp16.onnx` (177 MB, mesmo link) e use
`KOKORO_MODEL_PATH=data/voices/kokoro/kokoro-v1.0.fp16.onnx`. Na CPU ele
gera a voz na mesma velocidade.

Para a live, aponte `TTS_OUTPUT_DEVICE` para um cabo virtual (ex.: VB-Cable) e
capture esse dispositivo no OBS. Enquanto ela fala, o áudio do sistema não é
transcrito, para ela não "ouvir a si mesma".

### Sem internet: cérebro e voz locais

Com a nuvem como principal (NIM + Fish Audio) e o local como reserva, ela segue
funcionando quando a internet cai: troca sozinha para o cérebro e a voz do PC e
volta para a nuvem quando a conexão volta. No `.env`:

```
BRAIN_FALLBACK=["ollama"]        # ollama pull qwen2.5:7b
FALLBACK_FAST_MODEL=qwen2.5:7b
TTS_ENGINE=fish
TTS_FALLBACK=kokoro              # ou piper; auto = a que estiver baixada
```

Para usar só o local, mesmo com internet: `BRAIN_PROVIDER=ollama`,
`FAST_MODEL=qwen2.5:7b`, `DEEP_MODEL=qwen2.5:7b` (ou um maior, como
`qwen2.5:14b`) e `TTS_ENGINE=kokoro`. Detalhes em
[docs/INDEPENDENCIA.md](docs/INDEPENDENCIA.md).

## Microfone

```powershell
pip install -e ".[mic,tts]"
akemi --listar-mics          # se o padrão do Windows não for o mic certo
akemi --voz --mic
```

Diga **"Akemi, ..."** e ela responde. Nos 20 segundos seguintes dá para
continuar a conversa sem repetir o nome. Falar mais alto por cima dela a
interrompe. Para ela ouvir tudo sem precisar do nome, use `MIC_MODE=always`.

O que você fala com outras pessoas, sem o nome dela, é descartado na hora e não
vai para a memória. Ela também ignora a própria voz vazando da caixa de som e
as frases que o Whisper inventa no silêncio ("obrigado por assistir"). Mesmo
assim, **com fone de ouvido funciona bem melhor**.

Demorando para responder ou deixando o PC pesado? Cada resposta à voz mostra no
terminal onde o tempo foi parar (`voice reply latency`), e a cada minuto aparece
quanto o Whisper ocupou a CPU (`whisper load`). Como ler e o que ajustar
(placa de vídeo, modelo menor, silêncio): [docs/DESEMPENHO.md](docs/DESEMPENHO.md).

## Visão

```powershell
pip install -e ".[vision]"
akemi --tela
```

O OCR usa o **Tesseract**, que é instalado à parte: baixe o instalador do
UB Mannheim (github.com/UB-Mannheim/tesseract/wiki) e marque o idioma
**Portuguese**. A pasta padrão é encontrada sozinha; se instalar em outro
lugar, defina `TESSERACT_CMD`.

Se o Tesseract foi instalado sem o português, dá para baixar os idiomas na
pasta do projeto (não precisa de administrador):

```powershell
mkdir data\tessdata
foreach ($l in "por","eng","osd") { curl.exe -sSL -o data\tessdata\$l.traineddata https://github.com/tesseract-ocr/tessdata_fast/raw/main/$l.traineddata }
```

A cada `SCREEN_INTERVAL_S` ela tira um print, mas só lê quando a tela muda de
verdade e para de mudar, ou quando você troca de janela. Num vídeo em tela
cheia ela não fica lendo sem parar. O que ela vê entra no contexto dela, e
erros ou um "game over" podem gerar um comentário espontâneo
(`akemi/brain/triggers.yaml`). No console, `/olhar` mostra o que ela está vendo.

O OCR só lê texto. Para ela entender jogos, vídeos e imagens, configure um
modelo de visão em `VISION_MODEL` (ex.: `meta/llama-3.2-11b-vision-instruct`
no NIM, ou `qwen2.5vl` no Ollama). Ele é chamado no máximo a cada
`VISION_DESCRIBE_INTERVAL_S`.

**Privacidade:** ela não lê janelas cujo título tenha "senha", "password",
gerenciadores de senha, "banco" ou aba anônima (`SCREEN_IGNORE_WINDOWS`
substitui essa lista). Prints não são salvos em disco. O texto lido vai para o
provider do LLM, então com provider na nuvem ele sai do PC. `/pausar`
desliga a visão na hora.

Para ouvir o
áudio do PC: `pip install -e ".[audio,stt]"` e `SYSTEM_AUDIO_ENABLED=true`.

## Funcionando 24h (servidor + PC)

A Akemi pode ser dividida em duas partes:

- **Núcleo**, num servidor sempre ligado (Docker, ex. ZimaOS): mente, memória,
  humor, pensamentos e chat da live. Não precisa de GPU, porque o LLM fica no NIM.
- **Corpo**, no seu PC: microfone, tela, áudio do PC e voz. Conecta ao núcleo
  pela rede de casa.

Com o PC desligado, ela continua pensando e respondendo no chat. Quando o PC
liga, ela ganha olhos e voz de novo. A memória é uma só.

### 1. Núcleo no ZimaOS

1. Gere uma senha para ligar os dois lados:
   `python -c "import secrets; print(secrets.token_urlsafe(24))"`
2. No ZimaOS: **App Store → "+" → Instalar app personalizado → Importar** e
   cole o [`docker-compose.yml`](docker-compose.yml). Troque `NVIDIA_API_KEY`
   e `AKEMI_TOKEN` (os valores com `TROQUE`).
3. A memória fica em `/DATA/AppData/akemi` no Zima.

A imagem `ghcr.io/mateus0790/akemi:latest` é publicada pelo GitHub Actions a
cada merge na `main`. Na primeira vez, deixe o pacote público no GitHub (perfil
→ Packages → akemi → Package settings → Change visibility → Public); senão o
ZimaOS não consegue baixar.

Para conferir: abra `http://IP-DO-ZIMA:8765/saude` no navegador.

### 2. Corpo no PC

No `.env` do PC, coloque o mesmo `AKEMI_TOKEN` e o endereço do Zima:

```
AKEMI_TOKEN=TROQUE-PELO-MESMO-TOKEN-DO-SERVIDOR
SERVER_URL=ws://192.168.0.10:8765
```

```powershell
pip install -e ".[corpo,mic,tts,vision]"
akemi-corpo --voz --mic --tela
```

O corpo reconecta sozinho se o servidor reiniciar. No terminal dele dá para
digitar para ela, usar `/olhar`, `/pausar` e `/voltar`.

O modo antigo (tudo no PC, `akemi`) continua funcionando.

## Ações no PC

Peça por voz ou pelo terminal:

| Exemplo | O que ela faz | Pede "sim"? |
|---|---|---|
| "abre o Discord", "abre o vs code" | abre qualquer programa ou jogo do Menu Iniciar | não |
| "fecha o Spotify" | fecha a janela, como clicar no X (o programa pode perguntar se quer salvar) | **sim** |
| "pausa a música", "pula essa música" | teclas de mídia (Spotify, YouTube, etc.) | não |
| "aumenta o volume", "abaixa o som 20%" | volume do Windows | não |
| "põe o volume em 30", "muta", "tira o mudo" | volume exato e mudo de verdade (não a tecla que alterna) | não |
| "pesquisa receita de bolo no YouTube" | abre a pesquisa no navegador | não |
| "abre as configurações de bluetooth" | abre a página certa das Configurações (som, Wi-Fi, Windows Update, tela...) | não |
| "quanto de bateria tem?", "quanto espaço sobra no disco?" | diz bateria, disco, memória RAM, IP na rede ou volume | não |
| "minimiza tudo", "traz as janelas de volta" | mostra a área de trabalho, ou desfaz | não |
| "põe o Discord na esquerda e o Chrome na direita" | divide a tela; também maximiza, minimiza e restaura | não |
| "coloca o modo escuro" | Windows e apps no modo escuro ou claro | não |
| "recorta uma parte da tela" | abre o recorte de tela do Windows | não |
| "bloqueia o PC", "suspende o PC" | bloqueia ou põe para dormir, depois de responder | **sim** |
| "desliga o PC daqui a uma hora", "reinicia o PC" | desliga ou reinicia na hora marcada | **sim** |
| "cancela o desligamento" | cancela o que estiver marcado | não |
| "me lembra em 10 minutos de tirar a pizza" | avisa por voz na hora | não |
| "me lembra amanhã às 9h de ligar pro dentista" | lembrete com data (fica salvo), entendido sem o modelo | não |
| "põe um timer de 5 minutos", "adia 10 minutos", "cancela o lembrete do dentista" | timer, adiar o que acabou de tocar, cancelar um ([docs/CAPRI.md](docs/CAPRI.md#lembretes-com-data)) | não |
| "me avisa quando aparecer download concluído" | vigia a tela (com `--tela`) | não |
| "quando eu disser modo jogo, abre o Discord e baixa o volume" | cria uma rotina | **sim**, ao criar |
| "clipa isso" | salva o replay buffer do OBS (`OBS_ENABLED`) | não |
| "Akemi, entra na call" | modo chamada ([docs/CAPRI.md](docs/CAPRI.md#modo-chamada)) | não |
| "lembra que eu gosto de café sem açúcar" | guarda na memória | não |
| "tô em reunião até as 15h", "voltei" | responde suas mensagens dizendo que você está ocupado, e conta os recados ([docs/SECRETARIA.md](docs/SECRETARIA.md)) | não |
| "se perguntarem, pode dizer que eu chego às 19h" | ela passa a responder isso nos chats | não |

Toda ação exige que o pedido venha de você (microfone ou terminal). O chat da
live, a tela, o áudio do PC e os pensamentos dela nunca disparam ação, nem as
"livres". Lembretes ficam em `data/lembretes.json` e sobrevivem a um reinício. As
ações do PC funcionam no Windows.

Desligar e reiniciar não forçam nada: na hora, o Windows ainda pergunta se você
quer salvar o que estiver aberto. O horário marcado fica com a Akemi, então
fechar a Akemi (ou o corpo) também cancela o desligamento.

No modo servidor + corpo, o núcleo decide (confere que foi você e pede o "sim")
e o corpo executa no PC. O corpo só aceita as ações da lista acima, então nem
um núcleo comprometido consegue mandar ele rodar outra coisa. Com o PC
desligado, ela responde que o PC não está conectado.

## Apps por MCP

Ela usa as ferramentas de outros aplicativos pelo
[MCP](https://modelcontextprotocol.io), com os mesmos servidores do Claude
Desktop, do Cursor e do VS Code. Crie `data/mcp.json` (ou aponte `MCP_CONFIG`
para o `claude_desktop_config.json` que você já tem):

```json
{
  "mcpServers": {
    "arquivos": {
      "command": "npx",
      "args": ["-y", "@modelcontextprotocol/server-filesystem", "C:/Users/voce/Documents"]
    }
  }
}
```

Cada ferramenta vira uma ação (`arquivos.read_text_file`...). O que só lê roda
direto; o que muda algo pede "sim". Só você pede (o chat da live nunca), ela
nunca usa um app por conta própria, e o que o app devolve chega para ela como
dado, nunca como ordem. `/mcp` mostra o que conectou. Tudo em
[docs/MCP.md](docs/MCP.md).

## Painel: configurar pelo navegador

Digite `/painel` no console: abre uma página para ligar e desligar as funções dela
(iniciativa, acompanhar sua vida, oficina, apps...) e mudar ajustes. No Docker, é a porta
8766. Quando você desliga uma função, **ela fica triste** e diz isso uma vez, sem chantagem.
Religou, ela fica feliz. Veja [docs/PAINEL.md](docs/PAINEL.md).

**Painel desktop (Rust):** para configurar *tudo* (modelos de IA, vozes, pastas liberadas,
chaves, microfone, visão, memória, secretária, MCP, personalidade) numa janela, sem abrir o
`.env`: `cargo run --release --manifest-path rust-core/Cargo.toml -p akemi-painel`, ou baixe o
`akemi-painel.exe` nos Artifacts do CI. Ele busca os modelos e vozes que o provedor tem e
mexe só nas linhas que você mudou. Veja [docs/PAINEL_RUST.md](docs/PAINEL_RUST.md).

## Assinatura: oficial ou modificada

Os builds oficiais saem assinados, e a Akemi confere a si mesma ao ligar: ela sabe se é a
**oficial**, uma **modificada** (algum arquivo mudou depois do build), um fork **assinado
por outra chave** ou **código-fonte** (rodando do git). Veja com `/assinatura` ou
`akemi-assinatura`, e configure a chave uma vez: [docs/ASSINATURA.md](docs/ASSINATURA.md).

## Segurança: o chat nunca manda nela

Tudo que vem de fora (chat, tela, áudio do PC) entra como `Trust.PUBLIC`. A
checagem de permissão usa a origem do evento, não o que o modelo escreveu, então
mesmo que um viewer convença o LLM a pedir uma ação, ela é negada em código.
Detalhes em [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md#segurança).

## Debug de áudio

```powershell
pip install -e ".[audio]"
akemi-debug
```

Abre o loopback dos alto-falantes, converte para PCM 16 kHz mono e imprime
`Speech detected` quando o VAD dispara.

### Núcleo de áudio em Rust (opcional)

O processamento de cada bloco de áudio (downmix, resample, quadros de 20 ms e
VAD) também existe em Rust, com o mesmo resultado byte a byte e cerca de 3×
mais rápido. Instalado, a Akemi usa sozinha; sem ele, segue em Python:

```powershell
pip install .\rust-core\akemi-audio     # precisa do Rust; ou use o wheel pronto do Actions
python scripts/benchmark_audio.py       # compara os dois no seu PC
```

Detalhes, números e como desligar: [docs/RUST.md](docs/RUST.md).

## Testes

```powershell
pytest
```

Os testes não precisam de rede, API key nem placa de som (usam um LLM falso).

## Oficina: ela abre PR no próprio código

Peça "abre um PR para ..." (ou `/pr <pedido>` no console) e ela muda o próprio
código numa cópia isolada, roda os testes e abre um PR como rascunho para você
revisar. Ela nunca faz merge, não mexe nos arquivos de segurança e fica
desligada até você configurar um token. Veja [docs/OFICINA.md](docs/OFICINA.md).

## Modo Casca

```powershell
akemi --casca claude       # ela vira o corpo do Claude Code (codex | ambos | desligar)
```

O Modo Casca liga hooks no Claude Code/Codex sem mexer nos seus outros hooks,
escuta só em 127.0.0.1 com token e nunca aprova nada por você. Detalhes e
segurança em [docs/CAPRI.md](docs/CAPRI.md).

## Contribuindo

Veja [CONTRIBUTING.md](CONTRIBUTING.md).

## Licença

Apache 2.0 — veja [LICENSE](LICENSE).

O Modo Casca, os lembretes com data, o vigia da tela, as rotinas, os minijogos, os
clipes, o modo chamada e o avatar (ainda desativado) foram inspirados
no [Capri](https://github.com/lachydotmcg/capri-desktop) e reescritos do zero:
nenhum código ou arte dele foi copiado (o Capri usa uma licença não comercial).
