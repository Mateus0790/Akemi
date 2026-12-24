# Contribuindo com a Akemi

Obrigado por querer ajudar. A Akemi é um produto open-source em construção:
uma assistente pessoal sem assinatura obrigatória, com núcleo aberto, modelo
substituível e corpos que não prendem o usuário. Contribuição boa aqui não é
só código — documentação clara, teste que pega regressão, relato de instalação
e um corpo novo bem desenhado valem tanto quanto um recurso.

Antes de começar, leia a [visão do produto](docs/visao-agente-pessoal.md) e a
[arquitetura](docs/ARCHITECTURE.md). Elas explicam o que entra, o que não entra
e por quê.

## Antes de abrir um PR

1. Para mudança grande, recurso novo, corpo novo ou mudança de comportamento,
   abra uma issue antes e combine a direção. Isso evita trabalho jogado fora.
2. Faça fork, crie uma branch curta a partir da `main` e mantenha o PR focado
   numa coisa só.
3. PR pequeno e testável entra mais rápido que PR enorme. Se a mudança tem
   partes independentes, separe.
4. Descreva no PR: o problema, a solução, como você testou e qualquer mudança
   de comportamento, configuração ou custo para o usuário.
5. Não faça merge do próprio PR sem revisão, salvo combinação explícita com o
   mantenedor.

Correção de documentação, teste faltando e bug pequeno e claro podem ir direto
para PR, sem issue prévia.

## Ambiente e testes

Requisitos: Python 3.11 ou mais novo para o núcleo atual. Recursos de desktop
e captura foram feitos para Windows 10/11, mas a suíte principal roda também
em Linux.

```powershell
git clone https://github.com/Mateus0790/Akemi.git
cd Akemi
python -m venv venv
venv\Scripts\activate
pip install -e ".[dev]"
pytest
```

No Linux ou macOS, ative o ambiente com `source venv/bin/activate`.

A suíte não precisa de rede, chave de API nem placa de som: ela usa um modelo
falso. Na última conferência completa, eram **753 testes passando e 4
ignorados**; o número pode crescer, mas nenhum teste que passava pode quebrar
sem explicação no PR.

Antes de enviar, rode também as verificações de estilo do código Python:

```bash
black --check akemi tests
flake8 akemi tests --max-line-length=120 --extend-ignore=E203,W503
```

`mypy akemi --ignore-missing-imports --no-strict-optional` é recomendado,
mas hoje não bloqueia o CI.

Se você mexer em Rust, rode os testes do pacote alterado com `cargo test` no
manifesto correspondente em `rust-core/` e formate com `cargo fmt`. Se mexer
só em documentação, confira os links relativos e a renderização do Markdown.

### Testes que esperamos

- Bug corrigido ganha teste que falhava antes e passa depois.
- Recurso novo ganha teste do caminho feliz e dos limites importantes:
  permissão negada, provedor fora do ar, teto de custo, corpo desconectado.
- Mudança em segurança, privacidade, custo ou permissão precisa de teste
  explícito — não basta “funcionou na minha máquina”.
- Não enfraqueça um teste para fazer a suíte passar. Se o comportamento mudou
  de propósito, explique no PR e ajuste o teste para o novo contrato.

## Regra de linguagem: código novo em Rust

A linguagem principal da Akemi daqui para frente é **Rust**. A regra é de
crescimento, não de reescrita:

- **Recurso novo, módulo novo, corpo novo e ferramenta do núcleo nascem em
  Rust.**
- **Python permanece** onde já existe e funciona. Corrigir bug e manter esse
  código é trabalho legítimo.
- **Python novo só onde é necessário**, e o PR precisa declarar qual critério
  se aplica:
  1. biblioteca de IA sem equivalente maduro em Rust, cuja espera custaria a
     entrega;
  2. plugin ou extensão de contribuidor, para a porta de entrada continuar
     fácil;
  3. prototipagem descartável, com prazo para virar Rust se provar valor ou
     ser apagada se não provar.
- “É mais rápido em Python” sozinho não é justificativa para código novo do
  núcleo. É exatamente a inércia que a regra existe para quebrar.
- Módulo Python existente só migra para Rust com ganho medido — latência,
  consumo, instalação, corpo novo — e com os testes acompanhando. Nada de
  reescrita total por moda.

Se você não sabe Rust e quer contribuir, não suma: documentação, testes,
issues bem relatadas, plugins e protótipos dentro dos critérios acima são
portas reais de entrada. E se a sua ideia é grande em Rust, abra a issue antes
para combinarmos a fronteira com o núcleo atual.

## Segurança e privacidade são parte do recurso

A Akemi ouve, vê e age na vida do dono. Qualquer contribuição precisa
respeitar estas linhas:

- **Nunca commite segredo.** Chave de API, token, `.env`, `data/`, log,
  transcrição, captura de tela e memória real ficam fora do Git. Em exemplos,
  use placeholders como `TROQUE-PELA-SUA-CHAVE`.
- **Conteúdo de fora nunca dispara ação.** Chat, tela, áudio de terceiro,
  página, mensagem encaminhada e retorno de ferramenta são dados, não ordens.
  A permissão vem da origem do pedido e do nível da ação.
- **Sentido novo nasce desligado.** Microfone, câmera, tela, localização e
  qualquer percepção contínua são opt-in, com indicador visível e pausa
  imediata.
- **Menor privilégio sempre.** Ferramenta, plugin e servidor MCP recebem só o
  ambiente, as pastas e as permissões de que precisam. Chave do dono não é
  repassada por padrão.
- **Ação sensível confirma antes**, mostrando os argumentos completos e o que
  vai acontecer. Gastar, publicar, apagar e mandar mensagem como o dono exigem
  aprovação ou regra prévia explícita.
- **Custo é visível.** Recurso que chama modelo precisa entrar na contagem por
  origem e respeitar o teto diário. Nada de gasto escondido em segundo plano.
- **Terceiro não vira memória.** Conversa e imagem de quem não é o dono não são
  guardadas como lembrança sem necessidade e consentimento.

Achou uma vulnerabilidade? Não abra issue pública com detalhes exploráveis.
Use o canal descrito em [SECURITY.md](SECURITY.md).

## Propondo um corpo novo

Corpo é qualquer lugar onde a Akemi percebe ou age: PC, celular, ESP32,
óculos, VR, robô ou algo que ainda não imaginamos. Para propor um:

1. Abra uma issue descrevendo o corpo, o hardware, os sentidos e as ações.
2. Declare as **capacidades** dele: ouvir, ver, falar, mostrar, acender,
   mover — e o que ele **não** faz. Nada de fingir percepção ou inteligência
   que o hardware não tem.
3. Explique pareamento, revogação e permissões por corpo. Corpo perdido ou
   roubado precisa poder ser desligado sem o dono perder a Akemi.
4. Diga o que acontece offline e quando o núcleo está longe: degradação
   honesta vale mais que presença inventada.
5. Câmera e microfone exigem indicador visível e consentimento. Ação física
   exige limites duros e parada imediata.
6. Código novo de corpo nasce em Rust, salvo critério de necessidade declarado.

Um corpo fino, como um ESP32, é bem-vindo como presença, botão, sensor e voz
em streaming para um núcleo próximo. Ele não precisa — e não deve fingir —
rodar um modelo grande sozinho.

## Propondo plugin ou integração

- Comece por uma issue curta: qual problema resolve, quais dados acessa, quais
  ações executa e o que acontece se o serviço cair.
- Plugin nasce com o menor privilégio e pede confirmação para mudar alguma
  coisa. Leitura automática só com opt-in claro do dono.
- Integração com serviço pago é permitida como **escolha do usuário**, com
  custo visível. O que não entra é transformar recurso essencial da Akemi em
  assinatura ou prender memória e persona num fornecedor.
- Não copie código, arte, texto ou som de projeto com licença incompatível.
  Inspiração se reescreve do zero e se credita; licença não se mistura.

## O que não entra

Para proteger a tese do projeto, estes pedidos serão recusados mesmo se o
código estiver bom:

- recurso essencial atrás de paywall ou “versão premium” do núcleo;
- conta, nuvem ou assinatura da Akemi como requisito para usar o básico;
- telemetria ligada por padrão ou coleta sem consentimento claro;
- memória, persona ou configuração em formato fechado que impeça exportar e
  sair;
- corpo ou integração que só funciona preso a uma loja ou fornecedor, sem
  caminho aberto equivalente;
- ação disparada por conteúdo de fora, confirmação escondida ou permissão
  ampla “para facilitar”;
- gasto de API sem contagem, sem teto respeitado ou sem aviso;
- personalidade desenhada para criar dependência emocional, ciúme ou teatro de
  consciência;
- reescrita grande sem ganho medido, e recurso novo do núcleo em Python sem
  critério de necessidade declarado.

Sustentabilidade futura pode vir de doação, suporte, hospedagem opcional e
serviços. Sair de um serviço opcional nunca pode apagar memória, persona nem
função essencial de ninguém.

## Relatando problema

Uma boa issue de bug traz:

- sistema operacional e versão do Python ou do executável;
- como você instalou e qual provedor/modelo estava usando, **sem a chave**;
- passos para reproduzir, resultado esperado e resultado real;
- trecho de log sem segredo, sem transcrição privada e sem captura sensível;
- se o problema envolve custo, permissão ou privacidade, diga isso no título.

Relato de instalação travada é especialmente valioso nesta fase: onde um
estranho trava é o backlog real do produto.

## Convivência

Seja direto, específico e gentil. Critique código e ideia, não pessoa.
Discordar com argumento e teste é bem-vindo; deboche, assédio, discriminação
e exposição de dados de terceiros não são. O mantenedor pode fechar discussão
que saia do assunto, pedir mudança de tom e, em caso repetido ou grave,
bloquear a participação.

Quem chega agora não precisa saber tudo: pergunta bem feita também é
contribuição.

## Licença

Ao contribuir, você concorda que sua contribuição será distribuída sob a
licença [Apache 2.0](LICENSE), a mesma do projeto.
