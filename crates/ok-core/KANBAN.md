# Kanban — ok-core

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
- [x] **CORE-1.1** — workspace Cargo mínimo: `Cargo.toml` raiz com `[workspace]` e membros + `crates/ok-core` vazia compilando → aceite: `cargo check` no workspace
- [x] **CORE-1.2** — `rust-toolchain.toml` (stable pinado) + `justfile` (`fmt`/`lint`/`test`) → aceite: `just test` roda e os gates ficam verdes
- [x] **CORE-2.1** — tipos `AssetManifest` (`okpoly.asset/1`): kind, id, seed, sources, outputs, params, em serde → aceite: round-trip sem perda
- [x] **CORE-2.2** — JSON Schema `okpoly.asset/1` em `schemas/` + teste de reconciliação com o tipo → aceite: schema publicado e validado
- [x] **CORE-3.1** — `sha256_bytes` / `sha256_file` → aceite: vetores conhecidos passam
- [x] **CORE-3.2** — `preview_id` determinístico (hash do asset + params) + serialização JSON estável → aceite: mesma entrada gera o mesmo id/hash
- [x] **CORE-4.1** — constantes de convenção: metros, Y-up, 48 kHz, unidades de tempo (ms/s) → aceite: testes unitários
- [x] **CORE-4.2** — erros padrão (`thiserror`), alias `Result` e exit codes `0/1/2` → aceite: testes de mapeamento
- [x] **CORE-4.3** — envelope `--json` `{ok, data, error}` + helper `--seed` → aceite: testes de envelope e seed
- [x] **CORE-5.1** — sanitização de paths: sem `..`, sem caminho absoluto, sem escrita fora do projeto → aceite: testes de traversal e absoluto
- [x] **CORE-5.2** — helpers de TTL: parse/format/expiração → aceite: testes de expiração

## Bloqueios
_(vazio)_
