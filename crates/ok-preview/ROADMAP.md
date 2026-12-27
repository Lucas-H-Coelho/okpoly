# Roadmap — ok-preview (`okshot`)

**Missão:** barramento de prévias temporárias: guardar arquivos por hash, servir por HTTP local e expirar por TTL (padrão 10 min).

**Depende de:** ok-core.
**Consumido por:** ok-audio, ok-mesh, ok-world, ok-anim, ok-tex, studio, CLI.

## Passo a passo

### Fase 1 — store local
1. [ ] Layout `~/.cache/okpoly/previews/<id>/{meta.json,arquivo}`; `id = sha256(asset_hash + params)`.
2. [ ] `put`, `get`, `stat`, `gc`; TTL padrão 600 s; expiração preguiçosa.
3. [ ] Limite de disco/tamanho e remoção segura de expired.

### Fase 2 — servidor HTTP
4. [ ] Servidor em `127.0.0.1:4180` (porta configurável): `GET /p/<id>`, `/p/<id>/<name>`, `GET /health`.
5. [ ] `Content-Type` correto; `404` inexistente; `410` expirado; nada de listar diretório.
6. [ ] GC automático periódico no servidor + comando manual; graceful shutdown (SIGTERM/SIGINT).
7. [ ] Bind default só localhost (exigir `--host` explícito para fora).

### Fase 3 — CLI `okshot`
8. [ ] `okshot serve --port 4180 --ttl 600`
9. [ ] `okshot put <file> [--name N] [--meta f.json] [--ttl N] --json`
10. [ ] `okshot show <id> --json`, `okshot gc --json`, `okshot stat --json`

## Critérios de completude (Definition of Done)

- [ ] Gates: fmt, clippy `-D warnings`, `cargo test --release`.
- [ ] Prévias válidas servem 200 com tipo correto; expiradas não são mais servidas (410).
- [ ] `gc` remove tudo vencido; teste com TTL curto (ex.: 1 s) passa.
- [ ] Nenhum path fora do cache é servido (`..`, absoluto, symlink).
- [ ] `--json` estável; código de saída 0/1/2.
- [ ] Servidor só em `127.0.0.1` por padrão; shutdown limpo.
- [ ] Testes concorrentes (puts simultâneos) e de recuperação de lixo.
