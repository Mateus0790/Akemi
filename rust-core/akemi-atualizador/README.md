# akemi-atualizador

Auto-atualização da Akemi via GitHub Releases. Usado pelo CLI `akemi atualizar`
e pelo painel.

Confere semver, exige `SHA256SUMS.txt`, recusa Zip Slip e troca o executável
com rollback no Windows.

```powershell
cargo test --manifest-path rust-core/Cargo.toml -p akemi-atualizador
```
