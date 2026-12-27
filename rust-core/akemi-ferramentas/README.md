# akemi-ferramentas

Registro tipado de ferramentas, carregador determinístico de skills Markdown
e motor de política de execução da Akemi.

Este crate **não** executa ferramenta nenhuma. Ele guarda o catálogo, lê
`SKILL.md` e decide se um pedido `(ferramenta, origem, corpo)` pode seguir,
precisa do "sim" do dono, ou é recusado.

## Segurança

- A origem (`Trust`) vem de quem pediu, não do texto do modelo. O tipo é o
  mesmo de `akemi-registro`: `Owner`, `System` e `Public`.
- `Trust::System` é o nível confiável (Trusted) desta política.
- `Trust::Public` **nunca** executa `Escrita`, `Destrutiva` ou `Sistema`,
  mesmo que a ferramenta peça confirmação. Só lê se a política liberar
  (`permitir_leitura_publica`).
- `Trust::System` lê; escrita pede confirmação; destrutiva e sistema são
  negadas por padrão. Dá para configurar só a confirmação, nunca a
  auto-permissão.
- `Trust::Owner` lê e escreve; destrutiva, sistema ou `requer_confirmacao`
  pedem confirmação, salvo allowlist explícita.
- Se `corpos_permitidos` não está vazio e não contém o corpo, a decisão é
  sempre `Negar` (o ESP32 não roda ação de PC).

## API

```rust
use akemi_ferramentas::{
    CarregadorSkills, DefinicaoFerramenta, NivelRisco, PoliticaExecucao, RegistroFerramentas, Trust,
};

let mut registro = RegistroFerramentas::novo();
registro.registrar(DefinicaoFerramenta { /* nome, descricao, risco, ... */ })?;
registro.validar_chamada("hora", "{}")?;

let politica = PoliticaExecucao::nova().com_leitura_publica(true);
let decisao = politica.avaliar(registro.obter("hora").unwrap(), Trust::Owner, "pc");

let relatorio = CarregadorSkills::novo().carregar_diretorio("skills");
```

O nome da ferramenta é um slug ASCII `[a-z0-9_-]+`. `registrar` recusa
duplicata. `validar_chamada` exige objeto JSON e os parâmetros obrigatórios.

O carregador aceita frontmatter YAML simples (`name`, `description`, `tags`,
`tools`) e o corpo Markdown. Arquivo inválido entra no relatório; colisão de
nome e path traversal também. Nada disso entra em pânico.

## Testes

```powershell
cargo test --manifest-path rust-core/Cargo.toml -p akemi-ferramentas
```
