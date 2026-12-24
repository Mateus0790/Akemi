# Akemi — visão: o melhor agente pessoal possível para o Mateus

Documento de visão e arquitetura, escrito em 24/12/2026 a pedido do Mateus:
"pense bastante como a akemi deve funcionar já que ela é pra ser um melhor
agente pessoal possível".

Base: o que a Akemi já é na v0.2.0 (README e `docs/ARCHITECTURE.md` do repo),
o contexto real do Mateus e o que já existe ao redor dela. Nada aqui é
genérico de propósito: agente pessoal bom é o que encaixa na vida de uma
pessoa específica.

---

## 1. A tese em uma frase

**A Akemi não é mais um cérebro competindo com Tony stark, Claude e GPT —
ela é a presença contínua na vida do Mateus: os sentidos, a voz, a atenção
e a memória do dia a dia no PC e no celular dele, que sabe quando falar,
quando calar, quando agir sozinha e quando chamar um cérebro maior.**

Quem tenta ser "o melhor modelo" perde para a nuvem a cada trimestre. Quem
é a camada de presença — estar lá, perceber, lembrar, filtrar, falar na hora
certa — não tem concorrente, porque nenhum dos outros agentes mora no
computador dele, ouve a call, vê a tela e conhece a rotina.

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

## 2. Para quem ela existe

Para o Mateus, primeiro e acima de tudo. Ele:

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

Ser open-source e servir para outras pessoas é bem-vindo como efeito
colateral — nunca como objetivo que atrase o uso diário dele. Produto vem
depois de ela ser indispensável para um usuário só.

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
nova.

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
  ElevenLabs, Kokoro, Piper. Manter a abstração, mas com **um padrão que
  funciona sem pensar** e troca automática por falha/custo — não uma matriz
  que ele precisa administrar.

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

### 5.8 Modelo local vs. nuvem

Regra simples: **local para perceber e triar, nuvem para pensar e falar
bonito, delegação para trabalhar pesado.** Troca de provedor é
infraestrutura dela, não decisão diária dele: falha ou teto de custo troca
sozinha e conta depois. A identidade dela não mora em nenhum modelo — mora
na persona, na memória e no estado, o chip.

### 5.9 Conversa com os outros agentes

Tony, Claude e GPT são colegas de trabalho, não rivais nem subordinados. A
Akemi: lê o cérebro compartilhado antes de opinar em projeto; quando delega,
manda contexto pronto e critério de pronto; quando recebe, resume em voz e
registra a decisão onde os outros leem. Nada de dois agentes fazendo a mesma
tarefa em paralelo sem saber — quem pegou, registra; quem terminou, conta.
Se houver conflito de instrução, a palavra do Mateus mais recente vence, e
ela aponta o conflito em vez de escolher escondido.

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

## 7. Roadmap em fases curtas e testáveis

Cada fase só está pronta quando ele consegue **ver** a diferença no uso
diário. Nada de fase de três meses sem entrega.

### Fase 0 — Ela volta a ligar e não quebra (fundação)

Testes rodando, CI verde, instalação que funciona sem ler manual, padrão de
provider/voz que acende de primeira, painel mínimo bonito com pausar e
estado. **Pronto quando:** ele instala, fala "Akemi" e ela responde em voz,
e no dia seguinte ela continua de pé sem ele ter mexido em arquivo nenhum.

### Fase 1 — Presença que não irrita (o menor passo que muda o dia)

Orçamento de interrupção, resumo do dia em voz/painel (o que ela fez, o que
segurou, o que espera decisão), registro legível de ações e custo do dia.
**Pronto quando:** uma semana de uso sem ele querer desligar o som — e ele
consegue responder "o que você fez hoje?" só ouvindo o resumo.

### Fase 2 — Porteira da vida dele (filtro de atenção aplicado)

Secretária e notificações filtradas pelo critério dele (mensagem de verdade
sim, reel não), recados com urgência real, vigias que ele pedir ("me avisa
quando o render terminar / quando postar / quando chegar resposta").
**Pronto quando:** ele para de abrir app para checar se aconteceu algo — ela
conta, e só o que importa.

### Fase 3 — Memória de convivência que ele confia

Fatos com fonte e data, "o que você lembra de mim?" com corrigir/esquecer,
planos com data que ela acompanha sem cobrar, leitura/escrita do cérebro
compartilhado do Notion sem duplicar. **Pronto quando:** ela retoma um
assunto de dias atrás corretamente, sem ele reexplicar, e nunca inventa
lembrança — quando não sabe, diz que não sabe.

### Fase 4 — Orquestradora dos outros agentes

Delegar para Tony/Claude/GPT com contexto pronto, acompanhar pelo modo
Casca/MCP, trazer resultado resumido em voz e registrar decisão no Notion.
**Pronto quando:** ele pede por voz uma tarefa de verdade ("vê se o vídeo de
hoje postou e me conta") e recebe a resposta certa sem tocar no teclado.

### Fase 5 — Presença pública, se ele quiser (live/VTuber)

Chat da live com a mesma porteira, avatar bem acabado, clipes e chamada.
Só depois de ela ser indispensável no privado. **Pronto quando:** uma live
inteira com ela respondendo chat sem ele precisar moderar a assistente.

### O que NÃO fazer

- Não competir com modelo de nuvem em inteligência bruta nem prometer isso.
- Não transformar personalidade em produto: sem "consciência", sem ciúme, sem
  dependência emocional desenhada.
- Não abrir dez integrações novas antes de as atuais serem usadas todo dia.
- Não reescrever em outra linguagem por esporte; Rust onde mede ganho, Python
  onde itera rápido.
- Não monetizar nem divulgar antes de ela sobreviver um mês de uso diário
  dele sem manutenção manual.
- Não deixar o open-source mandar no roadmap: issue de estranho não passa na
  frente do uso do dono.

## 8. Como saber se está funcionando

- Ele deixa ela ligada. Métrica número um, sem romantizar.
- Interrupções espontâneas por dia: poucas, e a maioria útil quando ele
  avalia depois.
- Perguntas que ela responde sem ele repetir contexto.
- Coisas que ele parou de checar manualmente porque ela conta.
- Custo por dia dentro do teto, sem surpresa no fim do mês.
- Vereditos curtos dele virando ajuste em um dia, não em uma release.

## 9. A primeira decisão do Mateus

**Qual é o trabalho número um da Akemi nos próximos 30 dias?**

A recomendação deste documento: **presença diária no PC dele** (fases 0–2),
porque é o que nenhum outro agente faz e o que decide se ela fica ligada.
As alternativas reais são: focar em live/VTuber primeiro, ou focar em virar
produto open-source para outros. As três usam a mesma base, mas a ordem muda
tudo: o que se constrói, o que se mata e o que conta como pronto.

Decidido isso, o resto é execução em fases curtas, com ele julgando cada
entrega pelo uso — do jeito que ele já trabalha.
