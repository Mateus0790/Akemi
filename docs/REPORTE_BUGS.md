# Reporte opcional de bugs

Quando algo quebra, a Akemi pode ajudar a consertar a Akemi de todo mundo:
ela monta um relatório técnico e, **só com a sua aprovação**, transforma isso
numa issue no repositório original (`Mateus0790/Akemi`).

É opcional de verdade:

- **Nasce desligado.** Ligue no painel (“Reportar bugs (opcional)”) ou com
  `BUG_REPORT_ENABLED=true` no `.env`. Desligado, nem o relatório é montado.
- **Nada sai sem preview.** Ligado, ela monta o texto localmente e mostra:
  você aprova (`/bug_enviar`), edita o contexto (`/bug_editar <texto>`) ou
  descarta (`/bug_descartar`). Não existe envio silencioso em nenhum caminho,
  inclusive quando a quebra veio da autoevolução ou da oficina.
- **Para desligar:** painel ou `BUG_REPORT_ENABLED=false`. Desligar também
  descarta qualquer preview esperando.

## O que vai no relatório

Só campos técnicos, montados localmente:

- tipo e mensagem do erro, com um trecho resumido da pilha (arquivo, linha e
  função — sem valores de variáveis locais);
- versão da Akemi e sistema operacional/Python;
- contexto técnico curto e passos para reproduzir, quando houver;
- se a quebra veio de autoalteração (autoevolução/oficina), a marca de
  origem e um resumo/diff sanitizado da alteração;
- uma assinatura estável do erro, para o mesmo bug não virar issue repetida.

## O que nunca vai

- conversa, memória, recados, tela, áudio ou qualquer dado pessoal;
- chaves de API, tokens, senhas e segredos — os valores conhecidos das suas
  configurações são removidos literalmente, e padrões comuns de segredo
  (Bearer, `ghp_…`, `sk-…`, JWT, `CHAVE=valor`, URL com credencial) também;
- e-mail, CPF, cartão, telefone e caminhos com o seu nome de usuário.

Mesmo assim, confira o preview antes de aprovar: ele é a última palavra, e
texto editado passa pela limpeza de novo antes de sair.

## Como envia (sem conta obrigatória, sem servidor no meio)

- **Com token do seu GitHub** (`BUG_REPORT_GITHUB_TOKEN`, fine-grained, só
  permissão de *Issues: escrita* no repositório original): a issue é criada
  direto na API do GitHub, com a sua conta. O token fica só no seu `.env`;
  nunca vai no relatório nem no log. Senha nunca é pedida nem guardada.
- **Sem token:** ela gera um link de issue pré-preenchido e o texto copiável.
  Você abre, confere e confirma no GitHub — ou não abre, e nada acontece.

Nenhum servidor do projeto recebe nada: ou vai direto para o GitHub com a sua
conta, ou não vai.

## Anti-duplicata

Cada erro tem uma assinatura estável (tipo + mensagem normalizada + pilha).
O que já foi reportado fica registrado em `data/bug-reports.json`, só na sua
máquina. O mesmo bug de novo gera aviso em vez de segunda issue; se mudou
algo, edite o contexto e use `/bug_enviar forcar`.
