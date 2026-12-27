# Executável único em Rust (`akemi` / `akemi.exe`)

O `rust-core/akemi` gera um binário só, 100% Rust: `akemi.exe` no Windows e
`akemi` no Linux. Sem argumento, ele abre o painel desktop. Os outros
subcomandos inspecionam o estado local e atualizam o próprio executável a
partir das [GitHub Releases](https://github.com/Mateus0790/Akemi/releases).

O painel antigo (`akemi-painel`) continua existindo.

## Como obter

- **Release marcada:** página de Releases, arquivos `akemi-windows-x86_64.zip`
  ou `akemi-linux-x86_64.tar.gz`, mais `SHA256SUMS.txt`.
- **A `main` mais nova:** Actions → **Release Rust** → Artifacts
  `akemi-rust-windows` ou `akemi-rust-linux`.

Confira o hash antes de abrir:

```powershell
Get-FileHash .\akemi-windows-x86_64.zip -Algorithm SHA256
```

```bash
sha256sum -c SHA256SUMS.txt
```

## Comandos

```text
akemi                     abre o painel
akemi painel [pasta]      abre o painel
akemi versao              versão, alvo (OS/arch) e módulos
akemi status              pasta de dados, crates e bancos locais
akemi sessoes             sessões e eventos recentes
akemi auditoria           log recente e confirmações pendentes
akemi ferramentas         skills carregadas
akemi atualizar --checar  só consulta a última Release
akemi atualizar           baixa, confere o SHA-256 e troca o executável
```

`--repo dono/nome` troca o repositório (padrão: `Mateus0790/Akemi`).

## Auto-atualização

1. `GET https://api.github.com/repos/Mateus0790/Akemi/releases/latest`
   com `User-Agent: akemi/<versão>`.
2. A tag (`v1.2.3` ou `1.2.3`) é comparada com semver, não como texto.
3. Baixa o pacote da plataforma **e** o `SHA256SUMS.txt`. Sem o arquivo de
   somas, ou com hash diferente, a instalação é recusada.
4. Extrai só `akemi.exe` / `akemi`, recusando caminho com `..` (Zip Slip).
5. No Windows, o `.exe` em uso vira `akemi.exe.old`, o novo entra no lugar e,
   se a troca falhar, o `.old` volta. No próximo start o `.old` some.
   No Linux a troca é um `rename` atômico com permissão `0755`.

No painel, a checagem roda em segundo plano. Se houver versão nova, aparece
**Atualizar agora**. Depois de aplicar, feche e abra de novo.

## Cortar uma Release

```bash
git tag v0.3.0
git push origin v0.3.0
```

O workflow `.github/workflows/release-rust.yml` compila Windows e Linux,
gera os pacotes, monta o `SHA256SUMS.txt` e anexa tudo na Release da tag.

## Compilar

```powershell
cargo build --release --manifest-path rust-core/Cargo.toml -p akemi
```

O binário fica em `rust-core/target/release/akemi.exe` (ou `akemi` no Linux).
