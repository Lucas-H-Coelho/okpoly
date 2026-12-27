# Kanban — ok-preview

Regras: [`../../docs/build-playbook.md`](../../docs/build-playbook.md). WIP = 1.

## Pronto para fazer
_(vazio)_

## Backlog
_(vazio)_

## Em andamento
_(vazio)_

## Revisão
_(vazio)_

## Feito
- [x] **PREV-1.1** — crate `ok-preview` no workspace: `Cargo.toml` (edition 2024, dep `ok-core` por path) + `lib.rs` vazia compilando → aceite: `cargo check` no workspace
- [x] **PREV-1.2** — layout do store (`~/.cache/okpoly/previews/<id>/`, `meta.json` + arquivo) e helper de id via `ok_core::preview_id` → aceite: teste de escrita/leitura round-trip
- [x] **PREV-2.1** — `put`/`get`/`stat` com TTL (default 600 s): `put` grava arquivo + `meta.json`, `get` devolve bytes, `stat` devolve metadados → aceite: round-trip put/get/stat
- [x] **PREV-2.2** — `gc` + expiração preguiçosa: `get` de expirado vira erro de expiração; `gc` remove dirs vencidos → aceite: teste com TTL curto expira
- [x] **PREV-3.1** — servidor HTTP std-only em 127.0.0.1:4180 (porta configurável) com `GET /health` → aceite: `/health` responde 200
- [x] **PREV-3.2** — `GET /p/<id>` e `GET /p/<id>/<name>`: `Content-Type` correto, `404` inexistente, `410` expirado, sem listar diretório → aceite: 200/404/410 e Content-Type
- [x] **PREV-4.1** — CLI `okshot` (bin): `serve`, `put`, `show`, `gc`, `stat` com `--json` (envelope do ok-core) → aceite: saída `{id,path,url,expires_at}`
- [x] **PREV-5.1** — GC automático periódico no servidor + shutdown graceful (SIGTERM/SIGINT) + limite de disco → aceite: testes de expiração/limpeza
- [x] **PREV-6.1** — testes de segurança: path traversal, symlink e puts concorrentes → aceite: suíte completa verde

## Bloqueios
_(vazio)_
