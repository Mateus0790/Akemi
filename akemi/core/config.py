"""Settings loaded from environment / .env (pydantic-settings)."""

from __future__ import annotations

import re
from functools import lru_cache
from pathlib import Path
from typing import Literal

from pydantic import Field, field_validator
from pydantic_settings import BaseSettings, SettingsConfigDict

ProviderName = Literal["nim", "openai", "ollama", "llamacpp", "anthropic", "echo"]

# Valores de exemplo do .env.example e afins: contam como "não configurado",
# nunca como chave válida que só falha depois, no meio da conversa. A mesma
# regra vive no wizard em Rust (rust-core/akemi-setup).
_PLACEHOLDER_RE = re.compile(
    r"(troque|coloque|your[-_ ]|sua[-_ ]chave|placeholder|exemplo|example|xxxx|\.\.\.)",
    re.IGNORECASE,
)


def is_placeholder(value: str | None) -> bool:
    """True se o valor está vazio ou ainda é o exemplo do .env.example."""
    text = (value or "").strip().strip("\"'")
    return not text or bool(_PLACEHOLDER_RE.search(text))


class Settings(BaseSettings):
    """Todas as configurações da Akemi.

    Cada campo pode vir de uma variável de ambiente com o mesmo nome em
    maiúsculas (ex.: ``FAST_MODEL``) ou do arquivo ``.env``.
    """

    model_config = SettingsConfigDict(env_file=".env", env_file_encoding="utf-8", extra="ignore")

    # --- Cérebro: dois modelos (rápido para triagem/respostas curtas,
    # profundo para planejar e conversas complexas) ---
    brain_provider: ProviderName = "nim"
    fast_model: str = "nvidia/ising-calibration-1.5-31b"
    deep_model: str = "openai/gpt-oss-20b"
    deep_provider: ProviderName | None = None  # default = brain_provider
    llm_timeout_s: float = 30.0
    llm_temperature: float = 0.8
    # Teto de custo do cérebro (docs/CUSTO.md). 0 = sem teto, só registra o
    # uso por origem. Com teto, live/ocioso/iniciativa cortam em 80%, terceiros
    # em 95% e a conversa do dono só em 100%.
    llm_daily_token_limit: int = Field(default=0, ge=0)
    llm_daily_cost_limit: float = Field(default=0.0, ge=0.0)
    # Preço do provedor escolhido, por 1 milhão de tokens (na moeda que você
    # quiser acompanhar). Sem preço, o custo fica 0 e só o teto de tokens vale.
    llm_input_price_per_1m: float = Field(default=0.0, ge=0.0)
    llm_output_price_per_1m: float = Field(default=0.0, ge=0.0)

    nvidia_api_key: str = ""
    nim_base_url: str = "https://integrate.api.nvidia.com/v1"
    openai_api_key: str = ""
    openai_base_url: str = "https://api.openai.com/v1"
    ollama_base_url: str = "http://localhost:11434/v1"
    llamacpp_base_url: str = "http://localhost:8080/v1"
    # Cérebro local gerenciado: a Akemi liga o llama-server sozinha (sem Ollama).
    # O painel Rust baixa o motor e o .gguf para data/llm. Desligado = usa o
    # llama.cpp/Ollama/NIM que você já tiver, como antes.
    local_llm_managed: bool = False
    local_llm_model: str = ""  # caminho do .gguf; vazio = o primeiro em data/llm/models
    local_llm_port: int = Field(default=8080, ge=1, le=65535)
    # Camadas na GPU: o painel grava 0 (CPU), 32 ou 99. -1 = descobrir sozinho.
    local_llm_gpu_layers: int = Field(default=-1, ge=-1, le=999)
    anthropic_api_key: str = ""
    anthropic_model: str = "claude-haiku-4-5"

    # --- Cérebro reserva: se o principal cair (internet, NIM fora do ar), ela
    # troca sozinha para o próximo da lista e volta quando ele se recupera ---
    brain_fallback: list[ProviderName] = []  # ex. ["ollama"] ou ["ollama", "llamacpp"]
    fallback_fast_model: str = "qwen2.5:7b"  # nome do modelo no cérebro reserva
    fallback_deep_model: str = ""  # vazio = o mesmo do rápido
    brain_retry_after_s: float = 120.0  # depois disso tenta voltar ao principal

    # --- Personalidade e estado ---
    persona_file: Path = Path("akemi/brain/persona.yaml")
    data_dir: Path = Path("data")
    owner_name: str = "Mateus"

    # --- Identidade portátil, corpos e autoevolução ---
    body_name: str = ""  # nome deste corpo (vazio = nome do computador)
    chip_key: str = ""  # chave para assinar/verificar chips (akemi-chip)
    # Nasce desligada/opt-in: 0 = só com /evoluir. Para revisão automática,
    # SELF_IMPROVE_INTERVAL_S=21600 (6 h) — e mesmo assim ela só propõe,
    # salvo SELF_IMPROVE_AUTONOMOUS=true.
    self_improve_interval_s: float = 0.0
    # Nasce desligada/opt-in: autoevolução só muda sozinha se o dono ligar
    # (SELF_IMPROVE_AUTONOMOUS=true ou pelo painel). Desligada, espera /aprovar.
    self_improve_autonomous: bool = False
    self_improve_min_conversations: int = 6  # conversas novas para valer a revisão
    # Memória: ela resume os dias antigos (como quem dorme) para o banco não crescer sem fim.
    memory_consolidate_enabled: bool = True  # liga/desliga pelo painel
    memory_consolidate_interval_s: float = 21600.0  # 0 = só com /resumir
    memory_keep_days: float = 7.0  # episódios mais novos que isso ficam inteiros
    # Busca por significado (embeddings). Vazio = só por palavra, como antes.
    # "ollama" (nomic-embed-text, offline), "nim", "openai" ou "llamacpp" (--embeddings).
    memory_embed_provider: Literal["", "nim", "openai", "ollama", "llamacpp"] = ""
    memory_embed_model: str = ""  # vazio = o padrão do provedor
    memory_embed_timeout_s: float = 15.0
    memory_embed_interval_s: float = 60.0  # de quanto em quanto tempo indexa o que é novo
    # Vida do dono: ela anota planos e datas que você conta e puxa assunto depois.
    vida_enabled: bool = True
    vida_absence_hours: float = 20.0  # depois disso sem falar com ela, ela comenta que sentiu falta

    # --- Comportamento autônomo ---
    idle_think_interval_s: float = 180.0
    min_seconds_between_unprompted_speech: float = 60.0
    # Iniciativa (estilo J.A.R.V.I.S.): nos momentos de pensamento ela pode
    # fazer sozinha uma ação da lista abaixo e te contar o que fez.
    # Nasce desligada/opt-in: presença que não irrita não age sozinha sem o
    # dono ligar (INITIATIVE_ENABLED=true ou pelo painel).
    initiative_enabled: bool = False
    initiative_actions: list[str] = [
        "criar_tarefa",
        "concluir_tarefa",
        "lembrete",
        "midia",
        "volume",
    ]
    initiative_max_per_hour: int = 6
    chat_batch_window_s: float = 6.0
    chat_max_replies_per_minute: int = 6

    # --- Voz ---
    tts_engine: Literal["console", "piper", "kokoro", "fish", "elevenlabs"] = "console"
    # Voz reserva: se a principal falhar (Fish Audio ou ElevenLabs sem internet
    # ou sem créditos), a frase sai nesta. auto = com voz na nuvem, a local que você
    # tiver baixado (Kokoro, depois Piper); senão, o terminal.
    tts_fallback: Literal["auto", "console", "piper", "kokoro"] = "auto"
    # Fish Audio: voz principal na nuvem. Ver akemi/tts/fish_engine.py
    fish_api_key: str = ""
    fish_voice_id: str = ""  # id da voz (final de fish.audio/m/<id>); vazio = voz padrão
    fish_model: str = "s2.1-pro"  # s2.1-pro-free = grátis, para testar
    fish_latency: Literal["low", "normal", "balanced"] = "balanced"  # balanced/low começam a falar antes
    fish_speed: float = 1.0  # 0.5 a 2.0, >1 fala mais rápido
    fish_volume_db: float = 0.0  # ganho em dB (ex. -3 mais baixo, 3 mais alto)
    fish_language: str = ""  # vazio = detecta sozinho; ex. "pt"
    fish_sample_rate: int = 44100
    fish_base_url: str = "https://api.fish.audio"
    fish_timeout_s: float = 20.0
    # ElevenLabs: outra voz na nuvem. Ver akemi/tts/elevenlabs_engine.py
    elevenlabs_api_key: str = ""
    elevenlabs_voice_id: str = ""  # obrigatório: id da voz (no site, "Copy voice ID")
    elevenlabs_model: str = "eleven_multilingual_v2"  # eleven_flash_v2_5 = começa a falar mais rápido
    elevenlabs_stability: float | None = Field(default=None, ge=0.0, le=1.0)  # vazio = padrão da voz
    elevenlabs_similarity_boost: float | None = Field(default=None, ge=0.0, le=1.0)
    elevenlabs_style: float | None = Field(default=None, ge=0.0, le=1.0)
    elevenlabs_speed: float = Field(default=1.0, ge=0.7, le=1.2)  # >1 fala mais rápido
    elevenlabs_language: str = ""  # ex. "pt"; só nos modelos flash/turbo v2.5 e v3
    elevenlabs_sample_rate: int = 24000  # 44100 só nos planos pagos mais altos
    elevenlabs_base_url: str = "https://api.elevenlabs.io"
    elevenlabs_timeout_s: float = 20.0
    # Kokoro: voz feminina pt-BR (pf_dora). Ver akemi/tts/kokoro_engine.py
    kokoro_model_path: Path = Path("data/voices/kokoro/kokoro-v1.0.int8.onnx")
    kokoro_voices_path: Path = Path("data/voices/kokoro/voices-v1.0.bin")
    kokoro_voice: str = "pf_dora"
    kokoro_speed: float = 1.0  # >1 fala mais rápido
    piper_model_path: Path = Path("data/voices/pt_BR-faber-medium.onnx")
    piper_speaker_id: int | None = None
    piper_length_scale: float = 1.0  # >1 fala mais devagar
    piper_volume: float = 1.0
    tts_output_device: str | None = None  # nome/índice da saída de áudio (vazio = padrão)

    # --- Núcleo/corpo (akemi-servidor no ZimaOS, akemi-corpo no PC) ---
    akemi_token: str = ""  # segredo compartilhado entre núcleo e corpo
    server_host: str = "0.0.0.0"
    server_port: int = 8765
    server_url: str = ""  # onde o corpo acha o núcleo, ex. ws://192.168.0.10:8765

    # --- Oficina: ela mexe no próprio código e abre PR (docs/OFICINA.md) ---
    oficina_enabled: bool = False
    github_token: str = ""  # fine-grained, só este repositório: Contents e Pull requests (escrita)
    github_repo: str = "Mateus0790/Akemi"
    oficina_repo_dir: Path = Path(".")  # onde o repositório está clonado
    oficina_base: str = "main"
    oficina_per_day: int = 2
    oficina_model: str = ""  # vazio = DEEP_MODEL
    oficina_llm_timeout_s: float = 300.0  # escrever código demora mais que conversar
    oficina_test_timeout_s: float = 900.0

    # --- Reporte opcional de bugs (docs/REPORTE_BUGS.md) ---
    # Nasce desligado/opt-in. Ligado, ela só monta um preview local e
    # pergunta; nada sai sem aprovação, nem na autoevolução.
    bug_report_enabled: bool = False
    # Opcional: token fine-grained do próprio usuário, só Issues (escrita)
    # no repositório original. Sem token, ela gera link pré-preenchido.
    # Senha nunca é pedida nem guardada.
    bug_report_github_token: str = ""
    bug_report_repo: str = "Mateus0790/Akemi"  # repositório original

    # --- MCP: ferramentas de outros aplicativos (docs/MCP.md) ---
    mcp_enabled: bool = True
    # Arquivo(s) no formato do Claude Desktop/Cursor, separados por ";" ou lista JSON.
    # Vazio = data/mcp.json
    mcp_config: str = ""
    mcp_timeout_s: float = 60.0  # por chamada de ferramenta
    mcp_connect_timeout_s: float = 90.0  # o npx baixa o servidor na primeira vez
    mcp_max_tools: int = 60  # cada ferramenta ocupa espaço no prompt
    mcp_result_max_chars: int = 4000  # o que volta para o cérebro ler

    # --- Rede ---
    control_api_host: str = "127.0.0.1"
    control_api_port: int = 8765

    log_level: str = "INFO"
    log_json: bool = False

    # --- Percepção ---
    vad_aggressiveness: int = Field(default=2, ge=0, le=3)
    system_audio_enabled: bool = False  # ouvir o áudio do PC (WASAPI loopback) e transcrever
    # Fração máxima do tempo que o Whisper passa com o áudio do PC (o resto é seu)
    system_audio_max_load: float = Field(default=0.25, gt=0.0, le=1.0)
    mic_enabled: bool = False  # ouvir você pelo microfone
    mic_device: str | None = None  # nome/índice; vazio = padrão do sistema
    # wake_word: só responde se ouvir o nome dela (ou logo depois de uma conversa)
    # always: tudo que você falar é para ela
    mic_mode: Literal["wake_word", "always"] = "wake_word"
    wake_words: list[str] = ["akemi"]
    followup_window_s: float = 20.0  # tempo para continuar a conversa sem dizer o nome
    barge_in_rms: float = 1500.0  # volume mínimo para interromper enquanto ela fala
    # Reconhecer o dono pela voz (docs/VOZ.md). Só vale depois de akemi --cadastrar-voz.
    voice_id_enabled: bool = True
    voice_model_path: Path = Path("data/voices/wespeaker_en_voxceleb_resnet34.onnx")
    whisper_model: str = "small"
    whisper_device: Literal["auto", "cpu", "cuda"] = "auto"  # cuda = placa NVIDIA (bem mais rápido)
    whisper_threads: int = Field(default=0, ge=0)  # 0 = padrão (4); menos = PC mais leve, Whisper mais lento
    mic_end_silence_ms: int = Field(default=700, ge=200, le=3000)  # silêncio que encerra a sua fala
    stt_language: str = "pt"

    # --- Visão ---
    screen_enabled: bool = False  # olhar a tela (pip install -e ".[vision]" + Tesseract)
    screen_monitor: int = 1  # 1 = principal, 2 = segundo monitor...
    screen_interval_s: float = 5.0
    screen_change_threshold: float = 0.06  # fração da tela que precisa mudar
    ocr_lang: str = "por+eng"
    tesseract_cmd: str = ""  # vazio = procura no PATH / pasta padrão do Windows
    tessdata_dir: Path = Path("data/tessdata")  # idiomas do OCR (se a pasta existir)
    # Trechos de título de janela que ela nunca lê (vazio = lista padrão)
    screen_ignore_windows: list[str] = []
    # Modelo de visão para descrever a cena (jogos, vídeos). Vazio = só OCR.
    vision_model: str = ""
    vision_provider: ProviderName | None = None  # default = brain_provider
    vision_describe_interval_s: float = 45.0

    # --- Modo Casca: ela vira o corpo do Claude Code e do Codex (docs/CAPRI.md) ---
    # auto = o que você ligou com "akemi --casca claude|codex|ambos"
    casca: Literal["auto", "claude", "codex", "ambos", "desligado"] = "auto"
    # nada = não fala (veja com /casca); importante = fala quando pedem seu OK, terminam ou dão erro
    casca_voz: Literal["nada", "importante", "tudo"] = "importante"

    # --- Clipes pelo OBS: "clipa isso" salva o replay buffer (docs/CAPRI.md) ---
    obs_enabled: bool = False
    obs_url: str = "ws://127.0.0.1:4455"  # obs-websocket 5 (OBS 28+)
    obs_password: str = ""  # Ferramentas > Configurações do Servidor WebSocket
    obs_replay_autostart: bool = True  # liga o replay buffer se estiver desligado

    # --- Modo chamada: ela na sua call do Discord (docs/CAPRI.md) ---
    call_output_device: str = ""  # cabo virtual da voz dela na call, ex. "CABLE Input"
    call_announce: bool = True  # ao entrar, se apresenta e avisa que está ouvindo
    call_friends_can_ask: bool = False  # amigos pedem ações e você confirma
    call_friend_actions: list[str] = ["abrir_programa", "abrir_site", "pesquisar", "midia", "volume"]

    # --- Secretária nos chats: ela responde quem te manda mensagem (docs/SECRETARIA.md) ---
    secretaria_enabled: bool = False
    # ocupado = só enquanto você está ocupado ("tô em reunião"); sempre = responde toda mensagem
    secretaria_quando: Literal["ocupado", "sempre"] = "ocupado"
    secretaria_token: str = ""  # senha da ponte HTTP (vazio = AKEMI_TOKEN); mínimo 16 caracteres
    secretaria_host: str = "127.0.0.1"  # 0.0.0.0 para o celular alcançar pela rede de casa
    secretaria_port: int = 8767  # a 8766 é do painel
    secretaria_grupos: bool = False  # responder em grupos
    secretaria_ignorar: list[str] = []  # nomes ou números que ela nunca responde
    secretaria_max_por_contato: int = 4  # respostas por pessoa a cada 10 minutos
    telegram_bot_token: str = ""  # do @BotFather: ela responde no Telegram (docs/SECRETARIA.md)
    # Discord: bot oficial. Responde quando te marcam num servidor e na DM do bot.
    discord_bot_token: str = ""
    discord_dono_id: str = ""  # seu ID no Discord (Modo desenvolvedor → clique no seu nome → Copiar ID)
    discord_presenca: bool = False  # "Não perturbe" no Discord liga o modo ocupado (precisa do intent PRESENCE)
    # Teams: conta de trabalho/escola, pela API oficial (Microsoft Graph). Login: akemi --teams-login
    teams_client_id: str = ""  # registro de app no Entra ID (sem segredo, "public client")
    teams_tenant: str = "organizations"  # ou o ID/domínio da sua empresa
    teams_presenca: bool = True  # em reunião/ligação no Teams = modo ocupado, sozinho
    teams_intervalo_s: float = 15.0  # de quanto em quanto tempo ela olha as conversas

    # --- Avatar de desktop (docs/CAPRI.md): desativado por enquanto ---
    avatar_enabled: bool = False  # experimental: só liga com AVATAR_ENABLED=true
    avatar_scale: float = 1.0  # 0.5 a 3
    avatar_skin: Path | None = None  # pasta com parado.png, piscando.png, falando.png...
    avatar_perch: bool = True  # senta no topo da janela em foco (Windows)
    avatar_sleep_after_s: float = 300.0  # sem nada acontecendo, ela cochila

    # --- Painel no navegador (docs/PAINEL.md) ---
    painel_enabled: bool = True
    painel_host: str = "127.0.0.1"  # fora do PC (ex. Docker): 0.0.0.0, e precisa de AKEMI_TOKEN
    painel_port: int = 8766

    # --- Análise de arquivos (docs/ARQUIVOS.md) ---
    files_enabled: bool = True
    files_allowed_dirs: list[Path] = []  # sem nenhuma pasta liberada, a ação não existe
    files_allow_cloud: bool = False  # true = aceita mandar o conteúdo para um modelo na nuvem
    files_max_per_run: int = 12  # arquivos lidos por pedido, ao analisar uma pasta

    @field_validator(
        "nvidia_api_key",
        "openai_api_key",
        "anthropic_api_key",
        "fish_api_key",
        "elevenlabs_api_key",
        "akemi_token",
        mode="before",
    )
    @classmethod
    def _placeholder_is_empty(cls, value: object) -> object:
        # Valor de exemplo do .env.example conta como não configurado,
        # não como chave válida que só falha no meio da conversa.
        return "" if isinstance(value, str) and is_placeholder(value) else value

    @property
    def effective_deep_provider(self) -> ProviderName:
        return self.deep_provider or self.brain_provider


@lru_cache(maxsize=1)
def get_settings() -> Settings:
    return Settings()
