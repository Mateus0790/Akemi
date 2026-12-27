# akemi-contexto

Motor determinístico de orçamento e compactação do contexto de conversa da
Akemi. Estima tokens, poda saídas longas de ferramentas, resume turnos antigos
e devolve um relatório auditável. Não chama modelo nenhum.

Este crate **não** monta o prompt e **não** fala com o núcleo. Ele só decide o
que cabe no orçamento e o que pode ser compactado com segurança.

## O que nunca sai

- mensagens `Sistema` e `MemoriaDuravel`
- mensagens com `fixada: true`
- o último pedido do `Usuario`

Um par `ChamadaFerramenta` / `ResultadoFerramenta` com o mesmo `call_id` fica
junto: os dois permanecem ou os dois entram no resumo.

## Fases

1. **Poda** — em turnos fora da janela `manter_ultimos_turnos`, corta
   `ResultadoFerramenta` acima de `limite_chars_ferramenta`, preservando início
   e fim (UTF-8 seguro) e um marcador com os caracteres omitidos.
2. **Resumo** — se ainda passar de `limite_tokens - reserva_resposta`, colapsa
   turnos antigos numa mensagem `Resumo` com faixa de tempo, quantidade de
   turnos, ferramentas chamadas e pontos-chave.
3. **Emergência** — se um turno recente ainda estourar o orçamento, poda e
   corta o que não é obrigatório. Se nem `Sistema` + `MemoriaDuravel` + último
   pedido do usuário couberem, devolve `ErroContexto::OrcamentoInsuficiente`.

A compactação dispara quando o histórico cruza `limiar_compactacao_pct` do
orçamento disponível (padrão: 80%).

## API

```rust
use akemi_contexto::{compactar, Mensagem, OrcamentoContexto, Papel, SessaoCompactada};

let mensagens = vec![
    Mensagem::nova("sys", Papel::Sistema, "Você é a Akemi.", 1),
    Mensagem::nova("u1", Papel::Usuario, "Que horas são?", 2),
];
let orcamento = OrcamentoContexto::default();
let resultado = compactar(&mensagens, &orcamento)?;

let sessao = SessaoCompactada::capturar(&resultado.mensagens, &orcamento)?;
let json = sessao.para_json()?;
let de_volta = SessaoCompactada::de_json(&json)?;
```

O trait `ContadorTokens` permite plugar um tokenizador real no lugar do
estimador padrão (`EstimadorTokens`).

## Testes

```powershell
cargo test --manifest-path rust-core/Cargo.toml -p akemi-contexto
```
