# akemi-registro

Registro durável de ações e fila de confirmações pendentes da Akemi, em Rust.
O log e a fila ficam no mesmo SQLite (WAL ligado, schema e índices criados
sozinhos). Há banco em memória para testes.

Este crate **não** executa ação nenhuma. Ele só guarda o que foi pedido, o que
foi decidido e o que ainda espera o "sim" do dono.

## Segurança

- A origem (`Trust`) vem de quem pediu, não do texto do modelo.
- `Trust::Public` **nunca** entra na fila e **nunca** aprova nem recusa.
  A tentativa vira `Decisao::BloqueadaPorOrigem` no log e devolve
  `ErroRegistro::OrigemPublicaBloqueada`. O item pendente continua pendente.
- Só `Trust::Owner` aprova ou recusa.
- Várias confirmações convivem: um pedido novo não apaga o anterior.
- Item vencido é marcado `Expirada` ao listar pendentes, ao varrer ou ao
  tentar decidir.
- Antes de gravar, o módulo `redacao` mascara e-mail, CPF, chaves
  (`sk-...`, `ghp_...`, `AIza...`, `nvapi-...` e parentes) e tokens
  `Bearer ...` em `parametros_json`, `motivo`, `resultado_resumo` e no
  resumo humano da fila.

## API

```rust
use akemi_registro::{Registro, NovoRegistro, NovoPedido, FiltroRegistros, Trust, NivelAcao, Decisao};

let registro = Registro::abrir("data/registro.sqlite")?;
// ou: Registro::em_memoria()?;

registro.registrar(NovoRegistro { /* acao, parametros_json, origem, nivel, decisao, ... */ })?;
registro.listar(&FiltroRegistros { origem: Some(Trust::Owner), limite: Some(50), ..Default::default() })?;
registro.exportar_jsonl(&FiltroRegistros::default())?;

let item = registro.enfileirar(NovoPedido { /* acao, resumo_humano, parametros_json, origem, criado_em, expira_em */ })?;
registro.listar_pendentes(agora)?;
registro.aprovar(&item.id, Trust::Owner, agora)?;
registro.recusar(&item.id, Trust::Owner, Some("dono recusou"), agora)?;
registro.expirar_vencidas(agora)?;
```

Cada registro guarda `id`, `criado_em` (RFC 3339 UTC), `acao`,
`parametros_json`, `origem`, `nivel`, `decisao`, e os opcionais `ator`,
`motivo` e `resultado_resumo`.

A consulta aceita filtro por `origem`, `decisao`, `acao`, `limite` e `offset`.
A exportação JSONL escreve um objeto JSON por linha, já redigido.

## Testes

```powershell
cargo test --manifest-path rust-core/Cargo.toml -p akemi-registro
```
