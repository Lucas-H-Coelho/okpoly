# Roadmap — ok-registry (`okregistry`)

**Missão:** catálogo local de assets (hash, kind, tags, preview, busca) para a IA e o humano reutilizarem o que já foi gerado.

**Depende de:** ok-core, ok-preview.

## Passo a passo

1. [ ] Índice local (SQLite/JSON) com: sha256, kind, id, path, tags, metadados, preview id.
2. [ ] `add` (dedupe por hash), `list --kind`, `show <id>`, `search <termo>`; `--json`.
3. [ ] Integração com ok-preview (prévia opcional) e com o disco (`data/`).
4. [ ] Testes + skill `ok-registry`.

## Critérios de completude (Definition of Done)

- [ ] Gates: fmt, clippy `-D warnings`, `cargo test --release`.
- [ ] Dedupe por hash funciona; busca estável (resultado determinístico/ordenado).
- [ ] Sem binários no índice; só metadados + ponteiros.
- [ ] `list`/`search --json` estáveis; exit codes corretos.
- [ ] Skill `ok-registry` + testes.
