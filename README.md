# Akemi

[![CI](https://github.com/Mateus0790/Akemi/actions/workflows/ci.yml/badge.svg)](https://github.com/Mateus0790/Akemi/actions/workflows/ci.yml)
[![Testes](https://github.com/Mateus0790/Akemi/actions/workflows/tests.yml/badge.svg)](https://github.com/Mateus0790/Akemi/actions/workflows/tests.yml)

**A Akemi é uma assistente pessoal open-source: uma mente com muitos corpos,
sem assinatura obrigatória.**

Ela mora nos seus dispositivos, percebe o contexto que você autorizar,
lembra da convivência, conversa por voz e age com permissão. O modelo de IA
é substituível: pode rodar localmente, usar um provedor gratuito ou uma
chave de API paga escolhida por você. Trocar de modelo ou de provedor não
deve custar a memória, a personalidade nem a configuração da sua Akemi.

> O alvo não é a API paga. É o aprisionamento: conta obrigatória, recurso
> essencial atrás de paywall e memória presa num fornecedor só.

## Por que ela existe

Assistentes pessoais tendem a virar mais uma assinatura: você paga para
continuar acessando a própria memória, as próprias rotinas e o agente que
aprendeu como você vive. A Akemi segue o caminho contrário:

- **Núcleo gratuito e aberto**, sob Apache 2.0 — sem versão “premium” do cérebro.
- **Sem conta nem nuvem obrigatórias da Akemi.**
- **Modelo local, provedor gratuito e API paga** como opções equivalentes.
- **Custo visível**, com teto diário configurável para quem usa API.
- **Dados, memória e configuração do dono**, guardados localmente por padrão.
- **Corpos substituíveis**: nenhum dispositivo ou loja deveria prender a Akemi.

Computação não é mágica nem sempre gratuita: modelo local grande exige
hardware, e uma API de terceiro pode cobrar pelo uso. A diferença é que esse
custo é do caminho que você escolheu — não um pedágio da Akemi para liberar
a sua assistente.

## O que funciona hoje

A Akemi está em desenvolvimento ativo (versão `0.2.0`). Hoje ela já tem:

- **Presença no PC**: conversa por terminal e voz, microfone com interrupção,
  reconhecimento da voz do dono e respostas em streaming.
- **Percepção opt-in**: áudio do sistema e tela/OCR somente quando você liga
  esses sentidos; janelas sensíveis podem ser ignoradas.
- **Memória de longo prazo**: conversas e fatos em SQLite local, busca por
  relevância, consolidação de lembranças antigas e acompanhamento de planos
  e datas importantes.
- **Filtro de atenção**: eventos têm nível de confiança por origem; ela pode
  ignorar, observar, responder com um modelo rápido ou pensar com um modelo
  mais forte.
- **Ações com permissão**: ações livres, ações que pedem confirmação e ações
  proibidas. Conteúdo vindo de chat, tela ou áudio de terceiros não dispara
  ação.
- **Apps por MCP**: ferramentas de servidores MCP locais, com ambiente mínimo
  por servidor e confirmação para o que muda alguma coisa. Veja
  [docs/MCP.md](docs/MCP.md).
- **Custo acompanhado**: uso contado por origem e teto diário opcional, com
  degradação em etapas para o dispensável parar antes da sua conversa. Veja
  [docs/CUSTO.md](docs/CUSTO.md).
- **PC, servidor e celular**: núcleo no PC ou em servidor Docker, corpo no PC
  e app Android. A mesma Akemi responde onde você falou por último.
- **Secretária nos chats**: recados e respostas limitadas ao que você autorizou
  dizer. Veja [docs/SECRETARIA.md](docs/SECRETARIA.md).
- **Modo Casca**: ela acompanha agentes de código e avisa quando eles terminam
  ou pedem sua decisão, sem aprovar nada por você. Veja
  [docs/CAPRI.md](docs/CAPRI.md).
- **Painel de configuração** no navegador e painel desktop em Rust para ajustar
  funções sem depender só do `.env`.
- **Executável único em Rust** (`akemi.exe` / `akemi`) com o painel, o estado
  local e auto-atualização pelas GitHub Releases. Veja
  [docs/AKEMI_RUST.md](docs/AKEMI_RUST.md).
- **Chip de identidade**: exporta a identidade dela para levar a outro corpo
  ou guardar como backup.

Ainda **não** é uma experiência de “baixar, clicar e pronto” para todo mundo:
a instalação atual ainda pede configuração, e o assistente visual de primeira
vez faz parte da próxima fase. O avatar de desktop existe no código, mas está
desativado.

## Instalação

### Windows, sem instalar Python

Baixe `Akemi-windows.zip` na página de [Releases](https://github.com/Mateus0790/Akemi/releases), extraia
numa pasta sua — por exemplo `C:\Akemi` — e abra `Akemi.exe`.

Na primeira execução, ela cria um `.env` ao lado do executável e fecha.
Abra esse arquivo, configure o provedor escolhido e execute novamente.
Detalhes e comandos do executável estão em [docs/EXE.md](docs/EXE.md).

Para testar o fluxo sem chave de API:

```powershell
Akemi.exe --echo
```

> O executável ainda não é assinado para o Windows SmartScreen, então o
> Windows pode pedir confirmação antes de abrir.

### A partir do código

Requisitos: Python 3.11 ou mais novo. A captura de áudio do sistema e as
ações no desktop foram feitas para Windows 10/11; o núcleo e os testes também
rodam em Linux.

```powershell
git clone https://github.com/Mateus0790/Akemi.git
cd Akemi
python -m venv venv
venv\Scripts\activate
pip install -e ".[dev]"
copy .env.example .env
akemi --echo
```

No Linux ou macOS, ative o ambiente com `source venv/bin/activate` e copie o
arquivo com `cp .env.example .env`.

Depois de configurar um provedor no `.env`, inicie com:

```powershell
akemi
```

Os recursos de voz, microfone, visão e outros sentidos usam extras opcionais
do pacote. A configuração completa está comentada no
[`.env.example`](.env.example), e os guias específicos ficam em
[`docs/`](docs/).

## Escolha o cérebro

Você não precisa assinar nada da Akemi para usar a Akemi. Os caminhos atuais
são:

| Caminho | Como funciona | Troca |
|---|---|---|
| **Local** | Ollama ou servidor llama.cpp na sua máquina | Memória e persona continuam locais |
| **Provedor gratuito** | Conta/chave gratuita de um provedor compatível, quando disponível | Basta mudar a configuração |
| **API paga** | Sua própria chave de um provedor compatível | Custo visível e teto diário opcional |

Provedores de cérebro suportados hoje: NVIDIA NIM, OpenAI e APIs compatíveis
configuradas pelo endereço base, Anthropic, Ollama e llama.cpp. Também há um
modo `echo`, sem modelo, para testar o fluxo.

Exemplo de cérebro local com Ollama:

```ini
BRAIN_PROVIDER=ollama
FAST_MODEL=qwen2.5:7b
DEEP_MODEL=qwen2.5:7b
```

Exemplo com uma API paga ou gratuita compatível com OpenAI:

```ini
BRAIN_PROVIDER=openai
OPENAI_API_KEY=TROQUE-PELA-SUA-CHAVE
FAST_MODEL=MODELO-RAPIDO-ESCOLHIDO
DEEP_MODEL=MODELO-PROFUNDO-ESCOLHIDO
```

Para outro provedor compatível, ajuste também `OPENAI_BASE_URL` conforme a
documentação dele. Nunca coloque uma chave real em issue, PR, captura de tela
ou commit. Chaves ficam somente no seu `.env` local ou no cofre que você
escolher.

### Custo sem surpresa

Quando o provedor informa o uso, a Akemi registra os tokens reais; quando não
informa, registra uma estimativa marcada como estimativa. O uso é separado por
origem — conversa do dono, live, iniciativa, visão e outros bastidores.

Você pode configurar um teto diário em tokens ou em dinheiro. Ao se aproximar
dele, ela reduz primeiro o trabalho dispensável e preserva a conversa direta
com você até o limite final. Sem teto configurado, ela apenas registra o uso.
Detalhes em [docs/CUSTO.md](docs/CUSTO.md).

## Privacidade e confiança

Presença não pode significar vigilância opaca:

- Microfone, tela, áudio do sistema, avatar, iniciativa autônoma e
  autoevolução **nascem desligados** e são opt-in.
- Memória e configuração ficam nos seus dispositivos por padrão.
- O que vai para um provedor de nuvem depende do provedor e dos sentidos que
  você ligar; com modelo e voz locais, ela pode funcionar sem essa nuvem.
- A permissão de uma ação depende da **origem** do pedido, não apenas do texto
  que o modelo gerou. Chat da live, tela e áudio de terceiros são dados, não
  ordens.
- Servidores MCP locais recebem somente o ambiente mínimo declarado para eles;
  suas chaves de API não são repassadas por padrão.
- Ações sensíveis pedem confirmação mostrando o que será feito.
- Nunca publique `data/`, logs, transcrições, capturas de tela ou arquivos
  `.env`.

Use captura de áudio e tela somente em dispositivos e contextos em que você
tenha autorização. Para relatar uma vulnerabilidade, veja
[SECURITY.md](SECURITY.md).

## Uma mente, muitos corpos

A identidade da Akemi não deveria pertencer a um aparelho. A direção do
projeto é separar mente, memória e personalidade dos corpos que percebem e
agem:

| Corpo | Estado |
|---|---|
| **PC** | Funciona hoje; é o corpo mais completo |
| **Celular Android** | Funciona hoje, junto do PC ou com núcleo em servidor |
| **Servidor/Docker** | Funciona hoje como núcleo sempre ligado |
| **ESP32 e óculos** | Expansão planejada: presença e sentidos, com consentimento e indicador visível |
| **VR** | Horizonte: corpo imersivo para sessões, não presença contínua |
| **Robô** | O auge de longo prazo, com limites duros de segurança para ação física |

ESP32, óculos, VR e robô são direção de arquitetura, **não recursos prontos**.
Um microcontrolador, por exemplo, seria um corpo fino de presença e sensores
falando com um núcleo próximo — não um lugar para fingir que um modelo grande
roda localmente.

A visão completa está em
[docs/visao-agente-pessoal.md](docs/visao-agente-pessoal.md).

## Para onde o projeto vai

A prioridade atual é transformar a Akemi num produto que uma pessoa de fora
consiga instalar e usar sem ajuda:

1. **Release instalável e confiável** — primeira configuração visual, sem conta
   nem assinatura, com modelo local ou API à escolha.
2. **Presença que não irrita** — orçamento de interrupção, resumo do dia e
   registro legível do que ela fez.
3. **Porteira da atenção** — notificações, recados e secretária com permissões
   claras e auditáveis.
4. **Memória confiável e exportável** — ver, corrigir, apagar e levar a memória
   e a persona para outro lugar.
5. **Contribuição aberta** — documentação, exemplos e governança para quem
   quiser construir corpos, plugins e integrações.
6. **Presença pública** — live e VTuber depois que o uso privado estiver sólido.

A linguagem principal daqui para frente é **Rust**: código novo nasce em Rust,
e Python permanece onde já funciona ou onde é realmente necessário. Não há uma
reescrita total planejada; a transição é por crescimento e estrangulamento,
sem parar o produto.

## Documentação

- [Arquitetura](docs/ARCHITECTURE.md)
- [Visão do produto](docs/visao-agente-pessoal.md)
- [Executável do Windows](docs/EXE.md)
- [Custo e teto diário](docs/CUSTO.md)
- [Reporte opcional de bugs](docs/REPORTE_BUGS.md)
- [Apps por MCP](docs/MCP.md)
- [Voz e reconhecimento do dono](docs/VOZ.md)
- [Celular](docs/CELULAR.md) e [celular em Rust](docs/CELULAR_RUST.md)
- [Secretária nos chats](docs/SECRETARIA.md)
- [Painel](docs/PAINEL.md) e [painel em Rust](docs/PAINEL_RUST.md)
- [Executável único em Rust](docs/AKEMI_RUST.md)
- [Núcleo e áudio em Rust](docs/RUST.md)
- [Independência e reserva local](docs/INDEPENDENCIA.md)

## Contribuindo

Contribuições são bem-vindas — código, documentação, testes, corpos novos,
plugins e relatos de instalação são igualmente importantes nesta fase.

Leia o [CONTRIBUTING.md](CONTRIBUTING.md) antes de abrir um PR. Em resumo:
PR pequeno e testável, nenhum segredo no commit, conteúdo de fora nunca
dispara ação, e nenhum recurso essencial atrás de paywall.

## Licença e inspirações

A Akemi é distribuída sob a licença [Apache 2.0](LICENSE).

Ela é inspirada pela ideia de uma presença como o J.A.R.V.I.S. e por
companheiras de desktop como o Capri. Recursos inspirados no Capri foram
reescritos do zero, sem copiar código, arte, som ou texto dele; detalhes em
[docs/CAPRI.md](docs/CAPRI.md).
