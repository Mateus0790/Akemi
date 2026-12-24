# Akemi — visão: agente pessoal open-source, sem monopólio de assinatura

Documento de visão e arquitetura, escrito em 24/12/2026 a pedido do Mateus:
"pense bastante como a akemi deve funcionar já que ela é pra ser um melhor
agente pessoal possível".

Base: o que a Akemi já é na v0.2.0 (README e `docs/ARCHITECTURE.md` do repo),
o contexto real do Mateus e o que já existe ao redor dela.

## Decisão registrada — 24/12/2026

O Mateus decidiu em 24/12/2026: **"Akemi: produto open-source pra outros"**.
O trabalho número um dela nos próximos 30 dias é virar produto open-source
para outras pessoas usarem — não só presença pessoal no PC dele, nem
live/VTuber primeiro.

O que isso muda:

- **Sucesso muda de definição:** outra pessoa instala, configura sem ler
  manual, usa uma semana e continua usando. Não basta funcionar na máquina
  do Mateus, com o Mateus por perto para consertar.
- **O Mateus vira usuário nº 1 e mantenedor**, não o único usuário: o uso
  dele continua sendo o teste mais honesto, mas toda decisão de produto é
  julgada também pela pergunta "um estranho consegue isso sozinho?".
- **Instalação, documentação, releases e suporte viram trabalho de
  produto**, não enfeite: assistente visual de instalação, um provider
  padrão que funciona, painel bonito, docs de usuário e de contribuidor,
  FAQ e canal de feedback/issues entram no caminho crítico.
- **Live/VTuber sai do caminho crítico** e vira fase posterior; integrações
  demais e minijogos continuam fora.
- A tese de presença contínua e os cinco princípios não mudam — eles são o
  produto. O que muda é para quem eles precisam funcionar sem ajuda.

## Objetivo declarado — 24/12/2026

O Mateus declarou o objetivo dele com a Akemi, nas palavras dele:
**"Meu objetivo com a Akemi, é remover os monopólios de ia onde vai querer
cobrar uma assinatura"**. E esclareceu logo depois: **"Eu não ligo se a
pessoa vai querer usar uma chave de API paga"**.

Ou seja, o alvo não é API paga nem nuvem em si — é o **aprisionamento**:
assinatura obrigatória do agente, conta obrigatória, memória e personalidade
presas num fornecedor só, recurso essencial atrás de paywall. Usar chave de
API paga de terceiro é escolha legítima do usuário e não fere o objetivo;
modelo local, provedor gratuito e API paga são **opções equivalentes de
primeira classe**, com troca fácil e custo visível, sem a Akemi empurrar
nenhum deles e sem cobrar pedágio próprio.

Compromissos que nascem disso:

- **Núcleo gratuito e aberto para sempre**, sob licença permissiva: nenhum
  recurso essencial atrás de paywall, nenhuma versão "premium" do cérebro.
- **Sem conta obrigatória e sem nuvem obrigatória:** instala e usa sem se
  cadastrar em serviço da Akemi; se um dia houver serviço opcional, ele é
  isso — opcional, e sair dele não apaga a Akemi de ninguém.
- **Roda com modelo local quando o hardware permite** e aceita qualquer
  provedor/API compatível; trocar de modelo ou provedor não perde memória,
  personalidade nem configuração. A Akemi do usuário continua sendo dele.
- **O usuário é dono dos dados, da memória e da configuração**, em formato
  aberto e exportável. Exportar e sair é direito, não favor — inclusive
  sair para outro agente.
- **Honestidade de custo:** modelo local grande exige hardware; API de
  terceiro pode custar, e isso é custo do provedor escolhido, não
  assinatura da Akemi. O objetivo é remover o pedágio e o aprisionamento,
  não fingir que computação é grátis.

---

## Inspirações e ambição de plataforma — 24/12/2026

O Mateus compartilhou as inspirações e a ambição de longo prazo, nas
palavras dele: **"Minhas inspirações pra Akemi, é o auge da tecnologia,
como Jarvis, Capri. Pra mim o auge dela vai ser quando robôs de ia poder
rodar ela, mas por enquanto a tecnologia atual está travada em software como
óculos ou até seu Tamagotchi de ia da meta, mas isso é bom por que dá pra
expandir onde a Akemi vai poder rodar, meu maior objetivo também é expandir
os locais que ela funciona, até em esp32 ou óculos , ou até VR"**.

O que isso fixa na visão:

- **Jarvis como inspiração de presença:** uma inteligência que conhece o
  dono, percebe o ambiente, age nele com permissão e está disponível onde o
  dono estiver — não um app que se abre, uma presença que acompanha.
- **Capri como inspiração de corpo e convivência:** companheira de desktop
  feita por fãs que senta nas janelas, fala, entra nas chamadas, joga junto
  e vira o corpo do agente de código enquanto ele trabalha. A Akemi já
  absorveu as ideias que combinam com ela — avatar de desktop, Modo Casca,
  vigia de tela, rotinas de voz, modo chamada — **reescritas do zero, com
  visual próprio e sem copiar código, arte, som ou texto do Capri**, como
  registrado em `docs/CAPRI.md` do repo (o Capri é PolyForm Noncommercial;
  a Akemi é Apache 2.0 — ideia se inspira, licença não se mistura). É a
  prova viva da tese de corpos: a mesma Akemi já foi janela, voz na call e
  corpo de outro agente.
- **O auge de longo prazo é robô:** o ponto mais alto da ambição é um robô
  de IA rodando a Akemi como mente e persona. Isso é horizonte, não promessa
  de curto prazo — e é justamente por isso que a arquitetura precisa nascer
  separando mente de corpo.
- **A tecnologia atual é o caminho, não o limite:** hoje ela vive em
  software — PC, celular, óculos, dispositivos pequenos estilo
  "Tamagotchi de IA". Para o Mateus isso é bom: cada formato novo é mais um
  lugar onde a Akemi pode rodar. **Expandir onde ela funciona é objetivo
  central**, ao lado de remover o monopólio da assinatura.
- **Anti-monopólio também é anti-aprisionamento de corpo:** nenhum
  dispositivo, loja de aplicativos ou fornecedor de hardware prende a
  Akemi. Trocar de corpo — ou somar um corpo novo — não pode custar a
  memória, a personalidade nem a liberdade de trocar de modelo/provedor.

**Frase de ambição:** a Akemi é uma mente com muitos corpos — nasce no PC e
no celular, expande para ESP32, óculos e VR, e o auge dela é rodar num
robô; em nenhum desses corpos ela pertence a uma assinatura, a uma loja ou
a um fornecedor.

## 1. A tese em uma frase

**A Akemi é o agente pessoal open-source que quebra o monopólio da
assinatura: uma mente com muitos corpos — presença contínua na vida do
dono, do PC e do celular ao ESP32, aos óculos, ao VR e, no auge, a um
robô — com núcleo gratuito e aberto para sempre, sem conta nem nuvem
obrigatórias, rodando com modelo local ou com a API que o usuário
escolher, sem perder memória nem personalidade ao trocar de modelo, de
provedor ou de corpo.**

Quem tenta ser "o melhor modelo" perde para a nuvem a cada trimestre. Quem
é a camada de presença — estar lá, perceber, lembrar, filtrar, falar na hora
certa — não tem concorrente, porque nenhum dos outros agentes mora no
computador do dono, ouve a call, vê a tela e conhece a rotina. E quem cobra
assinatura para liberar o próprio agente cria o aprisionamento que a Akemi
existe para remover: aqui, o cérebro é substituível, a presença e a memória
são do usuário.

O trabalho dela, que Tony/Claude/GPT não fazem:

1. **Estar presente sem ser chamada.** Perceber tela, áudio, chat e horário,
   e transformar isso em ajuda no momento certo — ou em silêncio, que é a
   escolha certa na maioria das vezes.
2. **Ser a voz e o rosto da operação.** O Mateus já delega produção e
   postagem diária do Noxium a agentes; a Akemi é quem avisa por voz "postou
   às 12h, capa aplicada", "o render atrasou", "chegou mensagem de verdade
   no Instagram" — sem ele abrir cinco apps.
3. **Filtrar o mundo para ele.** Mensagem que importa vs. reel compartilhado,
   chat da live que merece resposta, alerta que pode esperar. Atenção é o
   recurso escasso dele; a Akemi é a porteira.
4. **Lembrar da vida, não só das tarefas.** Planos com data, o que ele disse
   que ia fazer, como foi, o que ele prefere. Memória de convivência, que
   nenhum agente de nuvem tem porque não convive.
5. **Orquestrar os cérebros maiores.** Quando o assunto é código, análise ou
   produção pesada, ela não finge ser o melhor modelo: ela prepara o
   contexto, chama Tony/Claude/GPT (via MCP, casca ou cérebro compartilhado
   do Notion), acompanha e traz o resultado de volta em voz, resumido.
6. **Não aprisionar ninguém.** Nenhuma assinatura, conta ou nuvem da Akemi
   entre o usuário e a própria assistente. Modelo local, provedor gratuito
   e API paga são caminhos equivalentes; trocar é um ajuste, não uma
   migração com perda.

## 2. Para quem ela existe

Para outras pessoas usarem — com o Mateus como usuário nº 1 e mantenedor.
O perfil de referência continua sendo ele, porque produto de agente pessoal
desenhado para "todo mundo" não encaixa em ninguém; mas cada escolha precisa
sobreviver a um estranho instalando sozinho. Ele:

- conversa em pt-BR, com instruções curtas e vereditos curtos sobre proposta
  concreta ("Curti n", "Vai fazendo ai", "Ent ta bom");
- já orquestra vários agentes pelo Notion como cérebro compartilhado e não
  quer carregar contexto entre eles na mão;
- delega operação contínua (Noxium: produzir e postar todo dia) mas audita a
  entrega e cobra qualidade vendo o resultado;
- se importa com acabamento: achou o Hermes "muito feio e cru", gostou do
  OpenCode. Ferramenta feia ele abandona, por mais poderosa que seja;
- quer renda com a IA trabalhando de forma automática, sem promessa de ganho
  e sem gastar sem aprovação;
- mistura assuntos sem cerimônia e decide pelo critério dele depois de ouvir
  os números.

Consequência direta: a Akemi tem que ser **bonita, rápida de entender e
obediente ao veredito curto**. Se cada ajuste exigir editar YAML e ler log,
ela morre igual às outras ferramentas cruas. Se ela falar demais, ele desliga
o som. Se ela agir sem contar, ele perde a confiança. O desenho inteiro
abaixo nasce disso.

Ser open-source para outros, sem monopólio de assinatura, é o objetivo
declarado dos próximos 30 dias.
Isso não afrouxa o padrão acima — endurece: se o Mateus, que conhece o
código, precisa de manual ou de arquivo editado na mão, um estranho desiste
na instalação. O uso diário dele é o laboratório; a régua de pronto é o
estranho que instala, usa uma semana e continua.

## 3. Os cinco princípios

### 3.1 Presença com freio: o silêncio é o padrão

Proatividade sem freio vira interrupção, e interrupção vira desinstalação.
Toda fala espontânea passa por um orçamento de atenção: quantas vezes ela já
falou hoje sem ser chamada, qual o custo de interromper agora (ele está em
call? jogando? codando?), qual o valor do que ela tem a dizer. A regra de
bolso: **se não vale interromper um amigo, não vale interromper o Mateus.**
Ela anota e entrega no próximo momento natural — quando ele chama, quando a
call acaba, no resumo do dia.

### 3.2 Confiança se constrói contando o que fez

Ela pode agir sozinha dentro do combinado, mas **tudo que ela faz fica
registrado e é contado** em linguagem simples: "respondi o chat", "segurei
três mensagens, uma era urgente", "o render do longo está em 60%". Nada de
ação invisível. E o veredito dele é lei: "para de fazer isso" desliga na
hora, sem discutir, sem reativar sozinha depois.

### 3.3 Local-first: a vida dele não sai da máquina sem motivo

Tela, áudio, transcrição e memória moram no PC dele. A nuvem entra para
pensar e falar melhor, com o mínimo de contexto necessário — nunca o fluxo
bruto de percepção. Janela de banco/senha não é lida, conversa de terceiros
não vira memória, segredo não é falado em voz alta nem gravado em log. Isso
já está no desenho atual (Trust por origem, moderação de saída) e é para
manter e endurecer, não relaxar.

### 3.4 Custo é uma funcionalidade, não uma surpresa

Agente ligado o dia todo com modelo grande é uma conta, não um produto. A
Akemi pensa em camadas: reflexo local sem modelo, modelo rápido para triagem
e conversa, modelo profundo só quando vale — e ela sabe quanto gastou hoje.
Teto diário configurável; ao aproximar do teto, ela degrada com elegância
(voz local, modelo menor, menos pensamento ocioso) e avisa. Nunca gastar
sem aprovação continua valendo para qualquer compra, assinatura ou API paga
nova. E custo visível não é purismo: se o usuário escolhe uma API paga,
ótimo — ela mostra quanto está custando e deixa trocar quando ele quiser,
sem empurrar provedor nenhum e sem cobrar pedágio próprio por cima. O que
ela nunca faz é transformar o próprio núcleo em assinatura.

### 3.5 Personalidade com função, não brinquedo

O jeito VTuber/parceira — humor, opinião, sarcasmo carinhoso — existe para
tornar a convivência boa e a comunicação eficiente, não para performar
consciência. Humor dela reflete estado real do sistema (cansada = fila
cheia, animada = tarefa fechada), não teatro. Se um traço de personalidade
atrapalha a tarefa, a tarefa vence. Ela é uma parceira competente que por
acaso é divertida, não uma personagem que por acaso ajuda.

## 4. O que mantém, o que muda, o que mata

### Mantém (é o coração e já está certo)

- **Barramento de eventos com Trust por origem** (OWNER/SYSTEM/PUBLIC) e a
  regra de ouro: conteúdo de fora nunca dispara ação. Isso é arquitetura de
  segurança de verdade, rara em agente pessoal.
- **Filtro de atenção em camadas** (ignorar / observar / rápido / profundo).
- **Memória SQLite com busca por relevância e consolidação** que resume o
  antigo e extrai fatos só das conversas com o dono.
- **Voz em streaming frase a frase, interrupção falando por cima, reconhecer
  a voz do dono** — outra pessoa conversa, mas não manda.
- **Núcleo e corpo separados** (cérebro num processo/servidor, sentidos no
  PC e no celular), com a mesma Akemi respondendo onde ele falou por último.
- **Ações com níveis de permissão** (livre / confirmação / proibida) e
  rotinas aprovadas por frase.
- **Secretária nos chats** com `pode_contar` explícito e recados — é filtro
  de atenção aplicado ao mundo real dele.
- **Modo Casca**: ela como corpo/voz dos agentes de código enquanto eles
  trabalham. É a tese da seção 1 já funcionando em miniatura.
- **Chip de identidade**: a Akemi é o jeito + memórias, não o modelo. Trocar
  de cérebro ou de corpo sem deixar de ser ela.

### Muda (existe, mas do jeito errado para o uso diário)

- **Configuração**: hoje são 40 variáveis de `.env` e YAMLs. Para o Mateus,
  o caminho feliz tem que ser: instalar, falar, ela funciona; ajustar por
  voz ou por um painel bonito, não por arquivo. `.env` continua existindo
  para quem mexe no código, mas deixa de ser a porta de entrada.
- **Painel**: precisa virar produto, não página de ajustes. É a cara dela
  quando ele olha: estado, o que ela fez hoje, o que está vigiando, custo do
  dia, botões grandes de pausar/liberar. Acabamento aqui é retenção.
- **Pensamento ocioso**: hoje reflete e decide se fala. Precisa virar
  **trabalho ocioso útil com orçamento**: revisar pendências, preparar o
  resumo do dia, checar se algo que ele pediu ficou pronto — e quase nunca
  virar fala espontânea. Pensar para servir, não para existir.
- **Vontade própria**: gostos e opiniões formados sozinha são charme, mas
  não podem competir com a agenda dele. Vontade vira tempero da conversa,
  nunca pauta que ela impõe. O núcleo de lealdade da persona já diz isso;
  falta o código respeitar com a mesma força.
- **Autoevolução e Oficina**: abrir PR no próprio código é ótimo; mudar a si
  mesma em produção, não. Evolução sempre como proposta revisável (PR,
  diff, antes/depois), com desfazer fácil. Ela propõe, ele aprova com um
  veredito curto.
- **Dois apps de celular** (Flutter e Rust) e núcleo em duas linguagens:
  escolher **um corpo móvel** e um caminho principal, e congelar o outro.
  Manutenção dividida é onde projeto pessoal morre.
- **Providers demais**: NVIDIA, OpenAI, Anthropic, Ollama, llama.cpp, Fish,
  ElevenLabs, Kokoro, Piper. Manter a abstração — ela é a liberdade de
  escolha que o objetivo pede — mas com **um padrão que funciona sem
  pensar**, runtimes locais abertos e APIs compatíveis como cidadãos de
  primeira classe, e troca fácil (automática por falha, manual por vontade)
  sem perder memória nem persona — não uma matriz que ele precisa
  administrar.

### Mata (ou congela sem culpa)

- **Minijogos por voz como frente de desenvolvimento.** Ficam se já
  funcionam; não recebem mais investimento. Não é o trabalho dela.
- **Secretária em quatro plataformas ao mesmo tempo.** WhatsApp e o que ele
  realmente usa primeiro; Teams/Discord/Telegram só se virar uso real.
  Superfície de integração é custo de manutenção e de segurança.
- **Avatar de desktop em Tk.** Se for ter presença visual, que seja bonita de
  verdade (overlay bem acabado ou VTube Studio na live) — avatar cru
  confirma o preconceito de ferramenta feia. Ou faz direito, ou não faz.
- **Qualquer recurso que exija ele ler documentação para usar.** Se precisa
  de manual, o desenho está errado para este usuário.

## 5. Arquitetura em blocos

```
 PERCEPÇÃO (corpos)        ATENÇÃO              MENTE                 SAÍDA
 PC: mic, tela, áudio  ┐   orçamento de    ┌─ reflexo (sem modelo)  voz (streaming,
 celular: mic, notif.  ├─► interrupção ──► ├─ rápido (triagem/      interrupção)
 live: chat            │   Trust por       │   conversa)            painel bonito
 agentes: casca/MCP    │   origem          ├─ profundo (só vale)    ações c/ permissão
 relógio: rotinas      ┘                   └─ delegar (Tony/Claude/ recados/resumo
                                                GPT via Notion/MCP)
 MEMÓRIA: episódio → fato → resumo → cérebro compartilhado (Notion)
 CONFIANÇA: registro de tudo que fez, custo do dia, desfazer, pausar
```

### 5.1 Percepção

Sentidos baratos e contínuos, interpretação cara e rara. VAD e detecção de
mudança de tela rodam local; Whisper e OCR só quando algo muda; modelo de
visão só quando a pergunta exige. Cada sentido tem interruptor visível e
indicador de "estou ouvindo/olhando" — presença sem vigilância opaca. No
celular, percepção é notificação e voz sob demanda, não captura contínua:
bateria e privacidade mandam.

### 5.2 Atenção

O filtro atual ganha o **orçamento de interrupção**: contexto (em call,
jogando, codando, madrugada), urgência real, novidade e quantas vezes ela já
interrompeu. Saídas possíveis, da mais comum para a mais rara: ignorar,
anotar para o resumo, sussurrar no painel, falar. Falar espontaneamente é o
último recurso, não a demonstração de inteligência.

### 5.3 Memória em camadas

1. **Episódio**: o que aconteceu, com hora e origem (SQLite, local).
2. **Fato**: o que é verdade sobre ele e a vida dele, extraído só de conversa
   com o dono, com data e fonte — fato velho perde para fato novo.
3. **Resumo**: consolidação periódica que aposenta episódio antigo sem apagar
   o que importa.
4. **Cérebro compartilhado (Notion)**: o que os outros agentes também
   precisam saber — projetos, decisões, compromissos. A Akemi lê antes de
   agir em assunto de projeto e escreve o que for durável, sem segredo,
   marcando o substituído em vez de apagar. Ela não duplica o Notion dentro
   dela nem tenta ser a memória única: memória de convivência é dela,
   memória de trabalho é compartilhada.

Ele pode perguntar "o que você lembra de mim?" e ver, corrigir e mandar
esquecer — memória sem botão de esquecer não é confiança, é arquivo.

### 5.4 Ferramentas e ações

Toda ação tem nível: **livre** (reversível e barata), **confirmação** (voz ou
toque, com o que vai acontecer dito em uma frase), **proibida sem ele**
(gastar, publicar em nome dele fora do combinado, apagar, mandar mensagem
como se fosse ele sem regra prévia). MCP entra como catálogo de ferramentas
com o mesmo crivo: ferramenta nova nasce em confirmação, e só vira livre
depois de ele aprovar o comportamento algumas vezes. Rotina aprovada é
contrato: ela executa igual, conta que executou e para se o mundo mudar.

### 5.5 Voz em tempo real

A conversa tem que parecer conversa: começar a responder em menos de um
segundo com uma frase curta enquanto o resto pensa, aceitar interrupção,
não ler markdown, não despejar lista em voz alta. Resposta longa vira resumo
falado + detalhe no painel/Notion. Voz principal na nuvem pela qualidade,
voz local de reserva sem drama — e ela avisa quando trocou, uma vez.

### 5.6 Presença visual

Uma cara só, bem acabada: painel/overlay com estado legível de relance
(ouvindo, pensando, falando, vigiando, pausada), o que ela fez hoje e o
custo do dia. Avatar VTuber é para a live, quando houver live — presença
diária é utilidade bonita, não personagem pulando na tela enquanto ele
trabalha.

### 5.7 PC e celular

Um núcleo, dois corpos. O PC é o corpo completo (tela, áudio, ações); o
celular é o corpo de bolso (voz, notificação filtrada, recado, controle:
pausar, aprovar, perguntar). Estado e memória são do núcleo; corpo novo
entra com token e pode ser revogado. Sem PC, ela degrada para secretária e
lembrete — útil, sem fingir que percebe o que não percebe.

### 5.8 Modelo local, API paga e provedor gratuito — sem pedágio

Regra simples: **local para perceber e triar, modelo maior para pensar e
falar bonito, delegação para trabalhar pesado** — e "modelo maior" pode ser
local, gratuito ou API paga, conforme o hardware e a vontade do dono.
Reflexo e triagem locais, modelos abertos pequenos/médios locais quando o
hardware permite, nuvem opcional e substituível, cache e teto de custo
segurando a conta de quem escolhe API. Troca de provedor é infraestrutura
dela, não decisão diária dele: falha ou teto de custo troca sozinha e conta
depois; vontade do usuário troca em um ajuste, sem perder memória,
personalidade nem configuração. A identidade dela não mora em nenhum
modelo — mora na persona, na memória e no estado, o chip, em formato
aberto e exportável.

### 5.9 Conversa com os outros agentes

Tony, Claude e GPT são colegas de trabalho, não rivais nem subordinados. A
Akemi: lê o cérebro compartilhado antes de opinar em projeto; quando delega,
manda contexto pronto e critério de pronto; quando recebe, resume em voz e
registra a decisão onde os outros leem. Nada de dois agentes fazendo a mesma
tarefa em paralelo sem saber — quem pegou, registra; quem terminou, conta.
Se houver conflito de instrução, a palavra do Mateus mais recente vence, e
ela aponta o conflito em vez de escolher escondido.

### 5.10 Uma mente, muitos corpos — camadas de capacidade

A Akemi é **uma mente com muitos corpos**: núcleo, persona e memória são
independentes do dispositivo; corpos são substituíveis, podem coexistir e
nenhum deles é a Akemi inteira sozinho por obrigação. É o chip de
identidade levado a sério como arquitetura de plataforma. Cada corpo
declara o que sabe fazer, e a mente usa o que existe sem fingir o que não
existe:

| Corpo | Papel | O que roda nele | O que NÃO fingir |
|---|---|---|---|
| **ESP32 / microcontrolador** | Corpo fino: presença física barata e sempre ligada | Botão, sensor, luz/LED de estado, microfone/alto-falante simples com voz em streaming para um cérebro próximo (PC/celular na rede local) ou nuvem opcional escolhida pelo dono | LLM grande no ESP32 não existe: ele percebe e fala por streaming, quem pensa é o núcleo. Sem rede, ele degrada para sinalizar estado e guardar recado curto, não para "pensar offline" |
| **Celular** | Corpo de bolso | Voz, notificação filtrada, recado, controle (pausar/aprovar/perguntar), percepção sob demanda | Captura contínua: bateria e privacidade mandam |
| **PC** | Corpo completo de hoje | Tela, áudio, ações, núcleo local, modelos locais quando o hardware permite | — |
| **Óculos** | Olhos e ouvidos sempre presentes | Câmera/microfone com indicador físico visível, voz, aviso curto no campo de visão ou no ouvido; interpretação pesada fora do óculos | Vigilância discreta: sem indicador e sem consentimento explícito por contexto, o óculos não percebe. Quem está ao redor também tem privacidade |
| **VR** | Corpo imersivo | Avatar bem acabado, espaço próprio, conversa cara a cara, presença em mundo virtual | Substituir o uso diário: VR é sessão, não presença contínua |
| **Robô** | Corpo físico — o auge | Percepção do ambiente, presença no espaço, ação física com limites duros de segurança | Autonomia física livre: ação no mundo real exige aprovação, limites de força/área/velocidade e parada imediata; robô não é só "um corpo com rodas" |

**Protocolo aberto de corpo** — é isso que torna "expandir onde ela roda"
engenharia, e não coleção de ports:

- **Descoberta e pareamento:** corpo novo entra com token do dono, se
  apresenta e pode ser revogado a qualquer momento. Corpo perdido ou
  roubado é revogado sem perder a Akemi: memória e persona não moram nele.
- **Capacidades declaradas:** cada corpo anuncia sentidos, saídas e ações
  que suporta (ouvir, ver, falar, mostrar, acender, mover). A mente planeja
  com o que foi declarado; capacidade nova de hardware vira recurso sem
  reescrever a mente.
- **Permissões por corpo:** o que o PC pode fazer, o ESP32 da sala não
  precisa poder. Permissão é do corpo + ação, revogável no painel, e corpo
  fino nasce com o mínimo.
- **Sincronização de memória e estado:** um núcleo é a fonte da verdade;
  corpos guardam cache mínimo para degradar bem e sincronizam quando a rede
  volta. Dois corpos falando ao mesmo tempo é uma conversa só, com a mesma
  Akemi — não duas instâncias brigando.
- **Degradação elegante offline:** sem rede ou sem núcleo próximo, cada
  corpo faz o que consegue de verdade (sinalizar, guardar recado, responder
  o reflexo local) e diz o que não consegue. Nunca inventar percepção nem
  memória para parecer presente.
- **Protocolo aberto e documentado:** qualquer pessoa pode construir um
  corpo novo — placa, óculos, robô — sem pedir permissão a uma loja. É o
  anti-monopólio aplicado ao hardware: o corpo é substituível, a Akemi é
  do dono.

### 5.11 Segurança e privacidade por corpo

- Câmera e microfone sempre com **indicador visível e consentimento** por
  contexto; pausar um corpo pausa aquele sentido na hora, sem negociação.
- Óculos e robô percebem terceiros: conversa e imagem de quem não é o dono
  não viram memória, e o indicador existe também para quem está ao redor.
- **Ação física em robô** exige aprovação do dono e limites duros
  (força, velocidade, área, parada de emergência física e por voz). Quanto
  mais corpo no mundo real, menos autonomia sem confirmação — nunca o
  contrário.
- Corpo revogado perde acesso na hora; segredo não mora em corpo fino, e
  nenhum corpo guarda a memória inteira sem necessidade.

### 5.12 Linguagem principal: Rust no núcleo, por estrangulamento — 24/12/2026

O Mateus declarou a direção, nas palavras dele: **"A linguagem principal
de programação dela to pensando em Rust, já que tende a ser a melhor
atualmente"**. E esclareceu a regra logo depois: **"Eu não pretendo migrar
todo código dela ainda pra Rust, mas as coisas novas em Rust, e somente o
necessário em python"**.

Ou seja, a regra é de **crescimento, não de reescrita**: código novo nasce
em Rust; Python fica só onde é necessário — o que já existe e funciona, e
o que o ecossistema de IA/plugins ainda só entrega bem em Python. Sem
migração total agora. Veredito honesto: **Rust sim, como linguagem
principal daqui para frente — por crescimento e estrangulamento
(strangler), nunca por reescrita de uma vez.** "Melhor linguagem" não
existe no abstrato; existe a linguagem certa para cada gargalo, e os
gargalos da Akemi apontam para Rust justamente onde ela quer chegar.

**Por que Rust combina com a tese dela:**

- **Um binário só, instalável sem runtime.** Produto open-source para
  estranho instalar em minutos (Fase 0) pede exatamente isso: baixar,
  abrir, falar — sem Python, sem venv, sem "instale a versão certa do
  interpretador". Instalação que não quebra é anti-monopólio na prática.
- **Performance e previsibilidade para presença contínua e voz em tempo
  real.** Ela fica ligada o dia todo ouvindo, triando e respondendo em
  streaming com interrupção: latência estável, sem pausas de coletor de
  lixo, consumo baixo de CPU/memória/bateria. Presença que pesa no PC é
  presença que o dono desliga.
- **Segurança de memória num agente que ouve, vê e um dia age.** Um
  programa sempre ligado, com microfone, câmera, ações no PC e, no auge,
  corpo de robô, não pode cair por erro de memória nem virar vetor de
  ataque por bug de baixo nível. O compilador de Rust cobra na escrita o
  que outras linguagens cobram em produção.
- **Cross-platform de verdade e caminho para embarcado.** O mesmo núcleo
  compila para PC e celular hoje e tem caminho para corpo fino
  ESP32/microcontrolador (`no_std` onde couber, corpo fino falando com o
  núcleo) — é a linguagem da expansão de corpos da seção 5.10, não só do
  desktop.
- **Ecossistema de áudio e IA local crescendo:** captura/streaming de
  áudio, inferência local (bindings de llama.cpp/whisper, runtimes ONNX),
  rede e concorrência assíncrona maduras. Não é o ecossistema de IA do
  Python, mas já cobre o que o núcleo precisa sem depender de nuvem.

**Custos e riscos reais, sem romantizar:**

- **Velocidade de desenvolvimento e ecossistema de IA/ML são mais fortes
  em Python.** Prototipar comportamento, testar provider novo, mexer em
  prompt e memória é mais rápido em Python, e é lá que a pesquisa de IA
  publica primeiro. Rust cobra mais tempo por recurso, principalmente no
  começo e em código de "cola" com APIs que mudam toda semana.
- **Contribuidor open-source encontra mais Python que Rust.** A régua da
  Fase 4 — alguém de fora abrir o primeiro PR útil só com a documentação —
  fica mais alta se tudo for Rust. Fechar a porta de entrada em nome da
  linguagem ideal também é uma forma de monopólio, só que de contribuidor.
- **Reescrever o que já funciona é caro e pode matar o produto.** São 734
  testes verdes e uma lógica de atenção/memória/voz validada na v0.2.0.
  Big bang de reescrita congela a Fase 0, joga fora comportamento já
  provado e troca um produto pausado por um produto em obra — o cemitério
  clássico de projeto pessoal.
- **Rust não resolve gargalo que não é de linguagem.** Se o problema é
  instalação, painel feio, provider que falha ou ela falando demais,
  trocar a linguagem não conserta nada. Migração sem gargalo medido é
  moda, não engenharia.

**Estratégia: código novo em Rust, Python só no necessário.**

- **A regra padrão é Rust.** Recurso novo, módulo novo, corpo novo,
  ferramenta do núcleo: nasce em Rust. Não é preferência estética, é a
  direção declarada — a Akemi cresce em Rust a partir daqui, e o Python
  existente encolhe em importância relativa a cada entrega, sem ninguém
  precisar parar o produto para reescrever o passado.
- **Rust assume a fundação e tudo que é novo:** instalador e binário
  único, corpo e protocolo aberto de corpo (seção 5.10), áudio e tempo
  real, segurança/permissões, desempenho e consumo — e qualquer capacidade
  nova do núcleo. É a camada que precisa ser rápida, estável e instalável
  em qualquer lugar — inclusive, no limite, no corpo fino.
- **"Necessário em Python" tem critério, não é gosto.** Python novo só
  entra quando pelo menos um destes é verdade, declarado no PR:
  1. **Biblioteca de IA sem equivalente maduro em Rust** — o recurso
     depende de ecossistema que hoje só existe bem em Python, e esperar o
     equivalente custaria a entrega.
  2. **Plugin/extensão de contribuidor** — a porta de entrada de quem vem
     de fora continua fácil; extensão da comunidade não é obrigada a nascer
     em Rust para existir.
  3. **Prototipagem descartável** — experimento para responder uma pergunta
     ("isso funciona?"), com prazo para virar Rust se provar valor ou ser
     apagado se não provar. Protótipo que fica sem decisão vira dívida.
  Fora desses casos, "é mais rápido em Python" não é justificativa: é
  exatamente a inércia que a regra existe para quebrar.
- **O Python que já existe fica, sem vergonha e sem crescer.** Os 734
  testes verdes e a lógica provada de atenção/memória/voz continuam
  valendo; manutenção e correção de bug neles são trabalho legítimo. O que
  não acontece é recurso novo do núcleo nascer ali por hábito.
- **Fronteira para o Python não voltar a crescer por inércia:**
  - **Contrato versionado** entre núcleo Rust e camada Python: tipos,
    eventos e permissões definidos uma vez, testados dos dois lados.
    Python chama o núcleo pela fronteira, nunca por atalho interno.
  - **Python não ganha responsabilidade nova do núcleo.** Se um módulo
    Python precisa crescer para um recurso novo, esse é o sinal de que o
    recurso nasce em Rust e o módulo Python só expõe o que já tinha.
  - **Revisão cobra a regra:** PR com código Python novo declara qual dos
    três critérios de necessidade ele atende; sem critério, o pedido é
    refazer em Rust. Vale para o mantenedor também — regra que não vale
    para o dono não é regra.
  - **Estrangulamento oportunista:** quando um módulo Python existente
    virar gargalo medido (latência, consumo, instalação que quebra, corpo
    novo que ele não alcança) ou for mexido fundo por outro motivo, ele
    migra para Rust com os testes acompanhando e o comportamento antigo
    como oráculo. Sem calendário de migração e sem big bang.
- **O que nunca migra por moda:** lógica de persona, memória e atenção que
  já está provada e muda toda semana, enquanto não for gargalo; integração
  com API que muda sem aviso, enquanto o critério de necessidade valer;
  qualquer coisa cuja única justificativa seja "Rust é melhor". Linguagem
  principal é direção de crescimento, não religião do repositório.

**Impacto no roadmap:** a Fase 0 **não espera** a migração — release
instalável e confiável primeiro, com o que já funciona, porque produto que
estranho instala vale mais que arquitetura perfeita sem usuário. O núcleo
Rust entra como **fundação da expansão de corpos** e da instalação sem
runtime, crescendo por estrangulamento conforme as fases avançam: primeiro
o binário/instalador e o protocolo de corpo, depois áudio/tempo real,
depois o que o uso medir. Se um dia o Python sumir do caminho crítico, que
seja porque cada pedaço foi estrangulado com ganho provado — não porque
alguém declarou uma reescrita.

## 6. Segurança — o que ela nunca faz

- Nunca executa ação a partir de conteúdo de fora (chat, tela, áudio de
  terceiro, página, mensagem encaminhada). Trust é da origem, não do texto.
- Nunca gasta, assina, compra ou publica fora do combinado sem aprovação
  explícita dele, na hora.
- Nunca manda mensagem se passando por ele fora de regra prévia escrita
  (`pode_contar` e limites da secretária), e sempre se identifica como
  assistente quando responde por ele.
- Nunca grava segredo em memória, log, Notion ou repo; nunca fala segredo em
  voz alta; chave mora só no `.env`/cofre local.
- Nunca se modifica em produção: evolução é PR revisável com desfazer.
- Nunca continua percebendo depois do "pausa": pausar é imediato, visível e
  sem negociação. E ela mostra o que percebeu enquanto estava ativa.
- Código e ferramentas rodam com o menor privilégio possível; ação no PC é
  lista permitida, não shell livre disfarçado.

## 7. Roadmap de produto em fases curtas e testáveis

Cada fase só está pronta quando **um estranho** consegue ver a diferença
usando sozinho, sem o Mateus por perto. Nada de fase de três meses sem
entrega, e nada de recurso novo antes de a porta de entrada funcionar.

### Fase 0 — Release instalável e confiável (fundação de produto)

Testes e CI verdes, versionamento com changelog e release no GitHub,
licença permissiva em texto canônico detectável, instalação em minutos com
assistente visual — sem editar `.env` na mão e **sem criar conta nem assinar
nada da Akemi**. O instalador detecta o hardware e recomenda o caminho
viável: modelo local aberto quando a máquina aguenta, ou conectar uma API
compatível — gratuita ou paga, escolha do usuário, custo estimado na tela.
Painel bonito mínimo com estado, pausar e custo do dia. Privacidade e custo
explicados na tela durante a instalação: o que fica local, o que vai para o
provedor escolhido, teto diário, telemetria só opt-in e desligada por
padrão.
**Pronto quando:** uma pessoa que nunca viu o repo baixa a release, instala,
fala "Akemi" e ela responde em voz — sem assinar nada da Akemi, sem abrir
arquivo de configuração e sem pedir ajuda; e consegue trocar de modelo ou
provedor depois sem perder a Akemi dela. A Fase 0 não espera a migração
para Rust (seção 5.12): release instalável primeiro com o que já funciona;
o núcleo Rust entra por estrangulamento como fundação da instalação sem
runtime e da expansão de corpos.

### Fase 1 — Presença que não irrita, para qualquer dono

Orçamento de interrupção, resumo do dia em voz/painel (o que ela fez, o que
segurou, o que espera decisão), registro legível de ações e custo do dia,
com os limites ajustáveis no painel. Documentação de usuário curta e FAQ
com as dúvidas reais da instalação.
**Pronto quando:** um usuário de fora passa uma semana com ela ligada sem
querer desligar o som — e consegue responder "o que você fez hoje?" só
ouvindo o resumo.

### Fase 2 — Porteira da atenção com segurança para terceiros

Notificações e secretária filtradas pelo critério do dono, recados com
urgência real e vigias sob pedido, com permissões explícitas por integração
e o contrato de segurança visível: segredos só no cofre/`.env` local, ação
a partir de conteúdo de fora nunca, gastar/publicar/mandar mensagem como o
dono só com aprovação ou regra prévia escrita.
**Pronto quando:** o usuário para de abrir app para checar se aconteceu
algo — e consegue auditar, no painel, tudo que ela fez em nome dele.

### Fase 3 — Memória de convivência que um estranho confia

Fatos com fonte e data, "o que você lembra de mim?" com corrigir/esquecer,
planos com data acompanhados sem cobrar, memória e persona em formato
aberto, exportar/apagar em um clique — inclusive para levar para outro
agente. Integração com cérebro compartilhado (Notion) como opção, não
dependência: quem não usa Notion tem a experiência completa.
**Pronto quando:** ela retoma um assunto de dias atrás corretamente, sem
reexplicação, nunca inventa lembrança — e o usuário consegue apagar tudo
que ela sabe dele sem tocar em arquivo.

### Fase 4 — Contribuidor consegue entrar (open-source de verdade)

Documentação de contribuidor, exemplos de extensão/ferramenta, guia de
arquitetura curto, issues organizadas com canal de feedback, releases
regulares com changelog legível, roadmap público e critério público do que
entra ou não — governança aberta, porque núcleo aberto com decisão fechada
também é uma forma de monopólio.
**Pronto quando:** alguém de fora abre o primeiro PR útil seguindo só a
documentação, e um usuário relata problema por issue e recebe resposta com
versão corrigida em release.

### Fase 5 — Presença pública (live/VTuber), fora do caminho crítico

Chat da live com a mesma porteira, avatar bem acabado, clipes e chamada.
Só depois de o produto ser indispensável no privado para usuários reais.
**Pronto quando:** uma live inteira com ela respondendo chat sem o dono
precisar moderar a assistente.

### Roadmap de corpos — ordem realista de expansão

Expandir onde ela roda é objetivo central, mas em ordem que a tecnologia e
o produto sustentam. Cada corpo novo só entra quando o protocolo aberto de
corpo (seção 5.10) já aguenta ele sem remendo:

1. **PC e celular — agora.** São os corpos completos que provam o produto
   open-source e o anti-monopólio. **Pronto quando:** as Fases 0–2 acima
   funcionam para um estranho nesses dois corpos. **Não prometer ainda:**
   nenhum outro corpo antes de a instalação e a presença diária estarem
   redondas aqui.
2. **Corpo fino ESP32 e óculos — expansão próxima.** ESP32 como presença
   física barata (estado, botão, sensor, voz por streaming para o núcleo
   próximo) e óculos como olhos/ouvidos com indicador e consentimento.
   **Pronto quando:** um estranho monta/pareia o corpo fino seguindo a
   documentação, fala com a mesma Akemi por ele, revoga o corpo e não perde
   nada — e o óculos nunca percebe sem indicador visível. **Não prometer
   ainda:** inteligência no ESP32, percepção contínua sem consentimento,
   nem óculos como substituto do celular.
3. **VR — depois.** Corpo imersivo com avatar e espaço próprio, reaproveitando
   a presença visual bem acabada. **Pronto quando:** uma sessão inteira de
   conversa cara a cara com a mesma memória e as mesmas permissões dos
   outros corpos. **Não prometer ainda:** VR como presença diária nem mundo
   virtual próprio como frente.
4. **Robô — o horizonte, o auge.** A Akemi como mente/persona de um robô de
   IA, com segurança física reforçada. **Pronto quando:** existir hardware
   acessível e a ação física passar pelo mesmo crivo de aprovação e limites
   duros da seção 5.11, demonstrado sem o dono por perto para socorrer.
   **Não prometer ainda:** prazo, autonomia física livre, nem que robô é o
   próximo passo — é a direção que a arquitetura protege, não a entrega do
   trimestre.

### O que NÃO fazer

- Não competir com modelo de nuvem em inteligência bruta nem prometer isso.
- Não transformar personalidade em produto: sem "consciência", sem ciúme, sem
  dependência emocional desenhada.
- Não abrir dez integrações novas antes de a instalação e o uso diário
  estarem redondos para estranhos; integração demais é suporte demais.
- Não reescrever em outra linguagem por esporte nem em big bang, e não
  deixar o Python crescer por inércia: código novo nasce em Rust, Python
  só onde é necessário pelos critérios da seção 5.12 (biblioteca de IA sem
  equivalente maduro, plugin de contribuidor, protótipo descartável);
  módulo existente só migra com ganho medido e testes acompanhando.
- Não monetizar o núcleo nunca: sustentabilidade vem de doação, suporte,
  hospedagem opcional e serviços — nunca de fechar recurso essencial atrás
  de assinatura. Se um dia houver serviço pago opcional, sair dele não pode
  apagar memória, persona nem função essencial de ninguém.
- Não fazer purismo anti-API-paga nem atacar empresa específica com
  afirmação não verificada: o posicionamento é contra lock-in e pedágio,
  não contra quem escolhe pagar um provedor.
- Não deixar o gosto do mantenedor atropelar o estranho: recurso que só o
  Mateus entende não entra no caminho feliz de ninguém.
- Minijogos e live/VTuber não voltam ao caminho crítico sem decisão nova.

## 8. Como saber se está funcionando

- Estranho instala sozinho, usa uma semana e continua **sem assinar nada
  da Akemi**. Métrica número um, sem romantizar — e o Mateus, usuário nº 1,
  deixa ela ligada também.
- Troca de modelo/provedor (local ↔ gratuito ↔ API paga) sem perder
  memória, personalidade nem configuração, medida em minutos e sem ajuda.
- Interrupções espontâneas por dia: poucas, e a maioria útil quando ele
  avalia depois.
- Perguntas que ela responde sem ele repetir contexto.
- Coisas que ele parou de checar manualmente porque ela conta.
- Custo por dia dentro do teto, sem surpresa no fim do mês.
- Vereditos curtos dele virando ajuste em um dia, não em uma release.
- Corpos somados sem perda: parear um corpo novo (e revogar um velho) sem
  perder memória, persona nem configuração — a expansão de onde ela roda
  medida como liberdade, não como coleção de gadgets.

## 9. A decisão tomada — e o próximo passo

**Decidido em 24/12/2026: produto open-source para outros, para remover o
monopólio da assinatura** (registros no topo deste documento). Presença
diária no PC do Mateus continua sendo o laboratório e live/VTuber vira fase
posterior; o caminho crítico dos próximos 30 dias é a Fase 0 virando release
que um estranho instala sozinho, usa sem assinar nada da Akemi e troca de
modelo/provedor sem perder a Akemi dele.

Próximo passo concreto de produto: fechar a Fase 0 — testes/CI verdes,
assistente visual de instalação sem editar `.env` e sem conta, detecção de
hardware recomendando modelo local viável ou API compatível à escolha do
usuário, licença permissiva detectável, changelog e primeira release no
GitHub — e colocar essa release na mão de uma pessoa de fora para instalar
sem ajuda. O que ela travar é o backlog real da Fase 1.
