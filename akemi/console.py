"""Modo console: converse com a Akemi pelo terminal, sem áudio.

    python -m akemi.console            # usa o provider do .env
    python -m akemi.console --echo     # sem API key (respostas de teste)
    python -m akemi.console --voz      # fala em voz alta (Fish Audio ou ElevenLabs; sem chave, Piper)
    python -m akemi.console --mic      # ouve você pelo microfone (diga "Akemi, ...")
    python -m akemi.console --tela     # olha a tela (OCR + modelo de visão opcional)
    python -m akemi.console --celular  # deixa o app do celular conectar (precisa de AKEMI_TOKEN)
    python -m akemi.console --cadastrar-voz   # ela aprende a reconhecer a sua voz
    python -m akemi.console --casca claude    # liga o Modo Casca (claude|codex|ambos|desligar)
    python -m akemi.console --teams-login     # entra na sua conta do Teams (secretária nos chats)

Comandos:
    /chat <nick> <mensagem>   simula uma mensagem do chat da live
    /olhar                    faz ela olhar a tela agora (precisa de --tela)
    /tela <texto>             simula algo visto na tela
    /audio <texto>            simula algo ouvido no áudio do PC
    /pensar                   força um momento de pensamento
    /estado                   mostra humor, objetivo, tarefas, gostos e opiniões
    /saude                    como ela está por dentro (cérebro em uso, voz, autocura, assinatura)
    /assinatura               se ela é a Akemi oficial ou uma versão modificada
    /painel                   abre o painel no navegador (ligar/desligar funções, ajustes)
    /mcp                      os apps conectados por MCP e as ferramentas de cada um
    /pausar | /voltar         pausa/retoma a autonomia
    /corpo                    mostra em que corpo ela está e os sentidos dele
    /voz                      reconhecimento da sua voz: cadastro, limites, quem ela ouviu
    /pr <pedido>              ela muda o próprio código e abre um PR (OFICINA_ENABLED)
    /prs                      os PRs que ela abriu ou tentou abrir
    /bug [descrição]          preview de reporte de bug (opcional, desligado por padrão)
    /bug_editar <contexto>    troca o contexto técnico do preview
    /bug_enviar [forcar]      aprova o preview e envia/gera o link da issue
    /bug_descartar            descarta o preview (nada sai da máquina)
    /evolucao                 o que ela mudou em si (e o que está pendente)
    /evoluir                  pede para ela revisar as conversas agora
    /memoria                  quanto ela lembra (lembranças, resumos, fatos)
    /resumir                  resume agora as lembranças antigas (MEMORY_KEEP_DAYS)
    /vida                     seus planos e datas importantes que ela anotou
    /esquecer_combinado N     ela esquece um plano ou data (número ou trecho)
    /desfazer N               tira uma mudança dela (/aprovar N, /rejeitar N sem modo autônomo)
    /chip <arquivo>           grava a identidade dela num chip (akemi-chip)
    /casca                    o que o Claude Code/Codex estão fazendo (Modo Casca)
    /lembretes                os lembretes pendentes
    /rotinas                  suas rotinas de voz ("quando eu disser X, faz Y")
    /jogar <jogo>             velha, forca, pedra ou adivinhacao (ou diga "vamos jogar forca")
    /chamada                  entra ou sai da call de voz (ou diga "Akemi, entra na call")
    /vigias                   o que ela está vigiando na tela
    /recados                  secretária nos chats: se você está ocupado, o que ela pode contar e os recados
    /dm <contato> <mensagem>  simula alguém te mandando mensagem (SECRETARIA_ENABLED)
    /sair
"""

from __future__ import annotations

import argparse
import asyncio
import sys

from akemi.core.config import Settings
from akemi.core.events import Event
from akemi.core.logging_setup import configure_logging
from akemi.core.orchestrator import Akemi, default_voice
from akemi.games.arcade import which_game


async def _ainput(prompt: str) -> str:
    return await asyncio.to_thread(input, prompt)


def lan_address() -> str:
    """O IP deste PC na rede de casa (para digitar no app do celular)."""
    import socket

    try:
        with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as s:
            s.connect(("10.255.255.255", 1))  # UDP: não manda nada, só escolhe a interface
            return s.getsockname()[0]
    except OSError:
        return "IP-DESTE-PC"


async def start_phone(akemi: Akemi):
    """Abre a porta para o app do celular. Devolve o servidor (ou None se não deu)."""
    from akemi.net.companion import CompanionHub
    from akemi.net.server import MIN_TOKEN_LEN

    s = akemi.settings
    if len(s.akemi_token) < MIN_TOKEN_LEN:
        print(
            "  (celular desligado: defina AKEMI_TOKEN com pelo menos 16 caracteres no .env. Gere com:\n"
            '   python -c "import secrets; print(secrets.token_urlsafe(24))")'
        )
        return None
    hub = CompanionHub(akemi, s.akemi_token)
    hub.install()
    akemi.phone = hub
    try:
        ws = await hub.serve(s.server_host, s.server_port)
    except OSError as exc:
        print(f"  (celular desligado: não consegui abrir a porta {s.server_port}: {exc})")
        return None
    print(f"  📱 App do celular: servidor ws://{lan_address()}:{s.server_port} (mesmo Wi-Fi, mesmo AKEMI_TOKEN)")
    return ws


async def run(echo: bool, voice: bool = False, mic: bool = False, screen: bool = False, phone: bool = False) -> None:
    settings = Settings()
    if voice:
        if settings.tts_engine == "console":  # TTS_ENGINE do .env escolhe a voz
            settings.tts_engine = default_voice(settings)
    if mic:
        settings.mic_enabled = True
    if screen:
        settings.screen_enabled = True
    if echo:
        settings.brain_provider = "echo"
        settings.deep_provider = None
    configure_logging(settings.log_level, settings.log_json)
    akemi = Akemi(settings)
    await akemi.start()
    akemi.bus.subscribe("jogo.tabuleiro", lambda e: print("\n" + e.text + "\n"))
    phone_ws = await start_phone(akemi) if phone else None
    if settings.avatar_enabled and akemi.avatar is None:
        print("  (avatar desligado: precisa do tkinter e de uma tela; veja docs/CAPRI.md)")
    if akemi.casca_listener is not None:
        print(f"  🤖 Modo Casca: acompanhando {', '.join(sorted(akemi.casca.sources))}")
    if akemi.secretaria is not None:
        where = ", ".join(akemi.secretaria.canais) or "nenhum chat ligado (veja docs/SECRETARIA.md)"
        print(f'  💬 Secretária nos chats: {where}. Diga "tô ocupado" e ela responde por você.')
    print("Akemi no console. Digite /sair para encerrar, /ajuda para comandos.\n")
    try:
        while True:
            try:
                line = (await _ainput("você> ")).strip()
            except EOFError:
                break
            if not line:
                continue
            if line in ("/sair", "/exit", "/quit"):
                break
            if line == "/ajuda":
                print(__doc__)
            elif line.startswith("/chat "):
                parts = line.split(maxsplit=2)
                if len(parts) < 3:
                    print("uso: /chat <nick> <mensagem>")
                    continue
                ok = akemi.chat_message(parts[1], parts[2])
                print("  (mensagem entrou no lote)" if ok else "  (mensagem bloqueada/ignorada)")
                akemi.chat.flush()
            elif line == "/olhar":
                if akemi.screen is None:
                    print("  (visão desligada: rode com --tela)")
                    continue
                seen = await akemi.screen.step(force=True)
                print(f"  (viu: {seen})" if seen else "  (nada legível na tela)")
            elif line.startswith("/tela "):
                akemi.observe("screen", line[6:])
            elif line.startswith("/audio "):
                akemi.observe("audio", line[7:])
            elif line == "/pensar":
                data = await akemi.mind.think(Event("tick.idle", source="console"))
                print(f"  (pensamento: {data.get('pensamento', '—')})")
            elif line == "/estado":
                print(akemi.state.describe())
            elif line == "/saude":
                print(akemi.describe_health())
            elif line == "/mcp":
                print(akemi.describe_mcp())
            elif line.startswith("/pr ") or line == "/prs":
                if akemi.oficina is None:
                    print("  (oficina desligada: veja docs/OFICINA.md)")
                elif line == "/prs":
                    print("\n".join("  " + r.describe() for r in akemi.oficina.history()[-10:]) or "  (nenhum ainda)")
                else:
                    print("  (trabalhando... isso leva uns minutos; ela avisa quando terminar)")
                    akemi._tasks.append(asyncio.create_task(akemi.open_pr(line[4:])))
            elif line == "/bug" or line.startswith("/bug ") or line.startswith("/bug_"):
                from akemi.bug_report import BugReportError

                try:
                    if line == "/bug" or line.startswith("/bug "):
                        report = akemi.prepare_bug_report(line[4:].strip())
                        print(report.preview())
                        notice = akemi.bug_reporter.duplicate_notice(report)
                        if notice:
                            print(f"  ({notice})")
                    elif line.startswith("/bug_editar"):
                        context = line[len("/bug_editar") :].strip()
                        if not context:
                            print("  uso: /bug_editar <contexto técnico>")
                        else:
                            print(akemi.edit_pending_bug_report(context).preview())
                    elif line.startswith("/bug_enviar"):
                        force = "forcar" in line or "forçar" in line
                        result = await akemi.approve_pending_bug_report(force=force)
                        print("  " + result.describe().replace("\n", "\n  "))
                        if result.status == "link":
                            print("  Texto copiável:\n" + result.copyable)
                    elif line == "/bug_descartar":
                        print("  " + akemi.discard_pending_bug_report().describe())
                    else:
                        print(
                            "  uso: /bug [descrição] · /bug_editar <contexto> · "
                            "/bug_enviar [forcar] · /bug_descartar"
                        )
                except (BugReportError, ValueError) as exc:
                    print(f"  ({exc})")
            elif line == "/voz":
                vid = akemi.senses.voice_id
                if vid is not None:
                    print(vid.describe())
                elif not akemi.settings.mic_enabled:
                    print("  (microfone desligado: rode com --mic)")
                else:
                    print("  voz não cadastrada: tudo no microfone vale como você. Use akemi --cadastrar-voz")
            elif line == "/corpo":
                st = akemi.state
                print(f"  corpo: {st.body or '—'} | sentidos: {', '.join(st.senses) or 'nenhum'}")
                if akemi.phone is not None:
                    ph = akemi.phone.status()
                    print(f"  celular: {ph['nome'] or 'desconectado'}{' (respondendo nele)' if ph['em_foco'] else ''}")
            elif line == "/evolucao":
                print(akemi.evolution.describe())
            elif line == "/evoluir":
                made = await akemi.evolve(force=True)
                print("\n".join(p.describe() for p in made) or "  (nada para mudar agora)")
            elif line == "/painel":
                if akemi.panel is None:
                    print("  (painel desligado: PAINEL_ENABLED=false, ou a porta estava ocupada; veja o log)")
                else:
                    import webbrowser

                    print(f"  {akemi.panel.url}\n  (o link tem a senha do painel: não mande para ninguém)")
                    try:
                        webbrowser.open(akemi.panel.url)
                    except Exception:  # noqa: BLE001 - sem navegador, o link já está aí
                        pass
            elif line == "/assinatura":
                from akemi.assinatura import self_check

                print(self_check().describe())
            elif line == "/vida":
                print("  " + (akemi.vida.describe() if akemi.vida else "(VIDA_ENABLED=false)").replace("\n", "\n  "))
            elif line.startswith("/esquecer_combinado"):
                which = line[len("/esquecer_combinado") :].strip()
                if akemi.vida is None or not which:
                    print("  uso: /esquecer_combinado <número ou trecho>")
                else:
                    print(f"  {akemi.vida.forget(which)} item(ns) esquecido(s)")
            elif line == "/memoria":
                print(akemi.describe_memory())
            elif line == "/resumir":
                print("  (resumindo...)")
                print("  " + (await akemi.consolidate_memory()).describe())
            elif line.split()[0] in ("/aprovar", "/rejeitar", "/desfazer"):
                cmd, _, arg = line.partition(" ")
                arg = arg.strip().lstrip("#")
                if not arg.isdigit():
                    print(f"  uso: {cmd} <número>")
                    continue
                try:
                    print("  " + akemi.decide_evolution(cmd[1:], int(arg)).describe())
                except ValueError as exc:
                    print(f"  (não deu: {exc})")
            elif line.startswith("/chip "):
                from pathlib import Path

                from akemi.storage.chip import ChipError, export_chip

                if akemi.state_path:
                    akemi.state.save(akemi.state_path)
                try:
                    info = export_chip(
                        Path(line[6:].strip()),
                        data_dir=akemi.settings.data_dir,
                        persona_file=akemi.settings.persona_file,
                        owner=akemi.settings.owner_name,
                        key=akemi.settings.chip_key,
                        memory=akemi.memory,
                    )
                    print(info.describe())
                except (ChipError, OSError) as exc:
                    print(f"  (não deu: {exc})")
            elif line == "/casca":
                if akemi.casca is None:
                    print("  (Modo Casca desligado: akemi --casca claude|codex|ambos)")
                else:
                    print(akemi.casca.describe())
            elif line == "/lembretes":
                items = akemi.reminders.pending
                print("\n".join(f"  #{r.id} {r.describe()}" for r in items) or "  (nenhum lembrete)")
            elif line.startswith("/jogar"):
                name = line[6:].strip() or "velha"
                try:
                    akemi.bus.publish(
                        Event("speech.say", {"text": akemi.arcade.start(which_game(name) or name)}, source="jogo")
                    )
                except ValueError as exc:
                    print(f"  ({exc})")
            elif line == "/chamada":
                said = akemi.call.stop() if akemi.call.active else akemi.call.start()
                akemi.bus.publish(Event("speech.say", {"text": said}, source="chamada"))
            elif line == "/rotinas":
                print("  " + akemi.routines.describe())
            elif line == "/vigias":
                print("  " + akemi.lookout.describe())
            elif line == "/recados" or line.startswith("/dm"):
                sec = akemi.secretaria
                if sec is None:
                    print("  (secretária desligada: SECRETARIA_ENABLED=true no .env; veja docs/SECRETARIA.md)")
                elif line == "/recados":
                    print(sec.describe())
                else:
                    parts = line.split(maxsplit=2)
                    if len(parts) < 3:
                        print("uso: /dm <contato> <mensagem>")
                        continue
                    from akemi.secretaria import Mensagem

                    reply = await sec.receive(Mensagem(parts[1], parts[2], "console"))
                    print(f"  💬 para {parts[1]}: {reply}" if reply else f"  (ela ficou quieta: {sec.last_skip})")
            elif line == "/pausar":
                akemi.pause.pause("console")
                print("  (pausada: só responde a você)")
            elif line == "/voltar":
                akemi.pause.resume()
                print("  (autonomia retomada)")
            else:
                akemi.owner_say(line)
            await asyncio.sleep(0.1)
    finally:
        if phone_ws is not None:
            phone_ws.close()
        await akemi.stop()


async def teams_login(settings: Settings) -> int:
    """Login por código na conta do Teams (docs/SECRETARIA.md). Guarda o acesso em data/teams.json."""
    from akemi.secretaria.teams import TOKEN_FILE, TeamsAuth, TeamsError

    if not settings.teams_client_id.strip():
        print("Falta o TEAMS_CLIENT_ID no .env (o registro de app no Entra ID). Veja docs/SECRETARIA.md.")
        return 2
    auth = TeamsAuth(settings.teams_client_id, settings.teams_tenant, settings.data_dir / TOKEN_FILE)
    try:
        account = await auth.device_login(print)
    except TeamsError as exc:
        print(f"Não deu: {exc}")
        return 1
    finally:
        await auth.aclose()
    print(f"Pronto, conectada ao Teams como {account or 'você'}. Com SECRETARIA_ENABLED=true, é só abrir a Akemi.")
    return 0


def _primeira_vez() -> None:
    """Sem configuração e com terminal: chama o wizard em Rust.

    O wizard é código novo em Rust (``akemi configurar`` /
    ``rust-core/akemi-setup``); aqui só detectamos a falta de configuração
    e chamamos o binário. Sem o binário compilado, mensagem clara em pt-BR
    — sem voltar a exigir edição manual do .env como único caminho.
    """
    import shutil
    import subprocess
    from pathlib import Path

    from akemi.core.config import Settings, is_placeholder

    if not (sys.stdin and sys.stdin.isatty()):
        return  # serviço/Docker: quem configura é quem instala
    settings = Settings()
    chave = {
        "nim": settings.nvidia_api_key,
        "openai": settings.openai_api_key,
        "anthropic": settings.anthropic_api_key,
    }.get(settings.brain_provider)
    if chave is None or not is_placeholder(chave):
        return  # já configurada (ou provider local/offline)
    # Ao lado do Akemi.exe vai o akemi-setup.exe (mesma pasta de trabalho);
    # no código-fonte, o binário compilado ou o `akemi` único no PATH.
    ao_lado = [str(Path(nome).resolve()) for nome in ("akemi-setup", "akemi-setup.exe") if Path(nome).exists()]
    candidatos = [shutil.which("akemi-setup"), *ao_lado, shutil.which("akemi")]
    for binario in candidatos:
        if not binario:
            continue
        comando = [binario] if Path(binario).name.startswith("akemi-setup") else [binario, "configurar"]
        if subprocess.run(comando, check=False).returncode == 0:
            return
    print(
        "Primeira vez por aqui e ainda falta configurar o cérebro.\n"
        "Rode o wizard em Rust:  akemi configurar\n"
        "(no código-fonte: cargo run --manifest-path rust-core/Cargo.toml -p akemi-setup)\n"
        "Ele pergunta nome e caminho e grava o .env sozinho. "
        "Pra só conhecer sem chave: python -m akemi.console --echo"
    )
    raise SystemExit(0)


def main() -> None:
    parser = argparse.ArgumentParser(description="Converse com a Akemi pelo terminal")
    parser.add_argument("--echo", action="store_true", help="usa o provider offline de teste")
    parser.add_argument(
        "--voz",
        action="store_true",
        help="fala em voz alta (voz do TTS_ENGINE; padrão: Fish Audio ou ElevenLabs, o que tiver chave; senão Piper)",
    )
    parser.add_argument("--mic", action="store_true", help="ouve você pelo microfone")
    parser.add_argument("--tela", action="store_true", help="olha a tela (OCR)")
    parser.add_argument("--celular", action="store_true", help="deixa o app do celular conectar")
    parser.add_argument("--cadastrar-voz", action="store_true", help="ela aprende a reconhecer a sua voz")
    parser.add_argument("--esquecer-voz", action="store_true", help="apaga o cadastro da sua voz")
    parser.add_argument("--listar-mics", action="store_true", help="lista os microfones e sai")
    parser.add_argument(
        "--casca",
        choices=["claude", "codex", "ambos", "desligar"],
        help="liga o Modo Casca: ela vira o corpo do Claude Code/Codex (e sai)",
    )
    parser.add_argument(
        "--teams-login", action="store_true", help="entra na sua conta do Teams para a secretária responder lá (e sai)"
    )
    args = parser.parse_args()
    if args.teams_login:
        raise SystemExit(asyncio.run(teams_login(Settings())))
    if args.casca:
        from akemi.casca.install import HookError, configure, save_mode

        settings = Settings()
        try:
            for msg in configure(args.casca):
                print(msg)
        except HookError as exc:
            raise SystemExit(f"Não deu: {exc}") from exc
        save_mode(settings.data_dir, args.casca)
        if args.casca == "desligar":
            print("Modo Casca desligado.")
        else:
            print("Pronto. Agora é só abrir a Akemi (akemi) e usar o assistente normalmente.")
        return
    if args.cadastrar_voz or args.esquecer_voz:
        from akemi.audio.voice_id import VOICE_FILE

        settings = Settings()
        if args.esquecer_voz:
            path = settings.data_dir / VOICE_FILE
            if path.exists():
                path.unlink()
                print(f"Cadastro da voz apagado ({path}). O microfone volta a valer como você.")
            else:
                print("Não tinha voz cadastrada.")
            return
        from akemi.audio.enroll import run_enrollment

        raise SystemExit(
            asyncio.run(
                run_enrollment(
                    settings.data_dir,
                    settings.voice_model_path,
                    settings.mic_device,
                    settings.vad_aggressiveness,
                )
            )
        )
    if args.listar_mics:
        from akemi.audio.mic import MicCapture

        print("\n".join(MicCapture.list_devices()))
        return
    if sys.platform == "win32":
        try:
            sys.stdout.reconfigure(encoding="utf-8")  # type: ignore[attr-defined]
        except Exception:
            pass
    if not args.echo:
        _primeira_vez()
    try:
        asyncio.run(run(args.echo, args.voz, args.mic, args.tela, args.celular))
    except KeyboardInterrupt:
        pass


if __name__ == "__main__":
    main()
