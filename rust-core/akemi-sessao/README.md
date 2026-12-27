# akemi-sessao

Motor de sessões orientadas a eventos da Akemi, em Rust. Vários corpos
(painel, celular, ESP32-S3) gravam eventos numa mesma conversa, sincronizam
pelo `seq` e ramificam o histórico sem alterar a sessão de origem.

O log vive em SQLite (WAL ligado, schema e índices criados sozinhos). Há
banco em memória para testes. A projeção `EstadoSessao` é pura: o mesmo
conjunto de eventos sempre reconstrói o mesmo estado.

Este crate **não** chama modelo nem ferramenta. Ele só guarda o protocolo
de eventos, atribui `seq` e reconstrói o estado.

## API

```rust
use akemi_sessao::{EventoSessao, NovaSessao, RepositorioSessao};

let repo = RepositorioSessao::abrir("data/sessoes.sqlite")?;
// ou: RepositorioSessao::em_memoria()?;

let sessao = repo.criar_sessao(NovaSessao {
    titulo: "Conversa".into(),
    modelo: "akemi".into(),
    corpo_origem: "painel".into(),
    timestamp_ms: None,
})?;

repo.registrar_evento(
    &sessao.id,
    "celular",
    EventoSessao::MensagemUsuario {
        id: "m1".into(),
        texto: "oi".into(),
    },
    None,
)?;

repo.listar_eventos_apos(&sessao.id, 0, 50)?;
repo.listar_sessoes(false)?;
repo.ramificar_sessao(&sessao.id, 1, "Ramo", "painel", None)?;
repo.exportar_jsonl(&sessao.id)?;
repo.projetar_sessao(&sessao.id)?;
```

Cada envelope guarda `seq` (monotônico por sessão), `sessao_id`,
`timestamp_ms`, `corpo_origem` e o `EventoSessao`. A sincronização
incremental usa `listar_eventos_apos(sessao_id, cursor_seq, limite)`.

## Testes

```powershell
cargo test --manifest-path rust-core/Cargo.toml -p akemi-sessao
```
