# Teto de custo do cérebro

A Akemi não cobra assinatura e não prende você num provedor: modelo local,
provedor gratuito e chave de API paga são escolhas suas. Mas quem usa API paga
precisa enxergar o gasto antes do extrato. Por isso ela conta cada chamada ao
modelo e, se você configurar um teto diário, degrada com elegância em vez de
gastar sem alarme.

## O que é contado

- Tokens reais, quando o provedor informa `usage` na resposta (OpenAI e
  compatíveis, Anthropic; no streaming ela pede o usage no fim).
- Estimativa marcada como estimativa, quando o provedor não informa
  (~4 caracteres por token; imagem conta como ~1 mil tokens).
- Tudo somado por origem: `dono`, `live`, `ocioso`, `iniciativa`, `triagem`,
  `visao`, `consolidacao`, `vida`, `autoevolucao`, `secretaria`, `arquivos`,
  `oficina`, `convidado`, `chamada`, `percepcao`, `sentimento`.

O registro do dia fica em `data/custo-llm.json` (sobrevive a reiniciar, zera
no dia seguinte), aparece no log a cada chamada e no relatório de saúde
(`/saude`), sem expor chave nenhuma.

## Configurar o teto

No `.env` (0 = sem teto, só registra — é o padrão):

```ini
# Teto em tokens por dia
LLM_DAILY_TOKEN_LIMIT=200000
# Ou teto em dinheiro por dia, com o preço do seu provedor por 1M de tokens
LLM_DAILY_COST_LIMIT=5.00
LLM_INPUT_PRICE_PER_1M=0.50
LLM_OUTPUT_PRICE_PER_1M=1.50
```

Os dois tetos podem valer juntos; o que apertar primeiro manda. Preço é o do
provedor que você escolheu, na moeda que você quiser acompanhar — a Akemi não
inventa tabela de preço de ninguém.

## Como ela degrada

| Uso do teto | O que para de chamar o modelo |
|---|---|
| 80% | live, pensamento ocioso, iniciativa, triagem, visão, consolidação, vida, autoevolução, percepção, sentimento |
| 95% | terceiros: convidado, chamada, secretária, arquivos, oficina |
| 100% | a conversa direta do dono (ela avisa que bateu no teto) |

A ideia: o dispensável cala primeiro, você é o último a ficar sem resposta.
No dia seguinte o contador zera sozinho. Para liberar antes, aumente o teto
no `.env` e reinicie.

## Defaults de presença (relacionado)

Presença que não irrita nasce quieta e pede licença para agir:

- `INITIATIVE_ENABLED=false` — iniciativa autônoma desligada (opt-in).
- `SELF_IMPROVE_INTERVAL_S=0` e `SELF_IMPROVE_AUTONOMOUS=false` — autoevolução
  desligada; `/evoluir` pede uma revisão na hora, e mesmo com revisão
  automática ligada ela só propõe, salvo você ligar o autônomo.
- Microfone, tela, áudio do PC e avatar seguem opt-in explícito
  (`MIC_ENABLED`, `SCREEN_ENABLED`, `SYSTEM_AUDIO_ENABLED`, `AVATAR_ENABLED`),
  todos desligados por padrão.

Quem já configurou essas variáveis no `.env` ou pelo painel mantém a escolha:
só o padrão de quem instala agora mudou.
