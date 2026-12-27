# Roadmap — ok-core

**Missão:** fundação compartilhada do monorepo: workspace Cargo, manifest de asset, hash, convenções, erros e helpers de CLI.

**Depende de:** nada.
**Consumido por:** todas as crates.

## Passo a passo

### Fase 1 — esqueleto do workspace
1. [ ] `Cargo.toml` na raiz com `[workspace]` e membros.
2. [ ] `rust-toolchain.toml` (stable pinado), `justfile` com `fmt`/`lint`/`test`.
3. [ ] `ok-core` vazia que compila e é consumida pelas demais.

### Fase 2 — manifest e hash
4. [ ] Tipos `AssetManifest` (`okpoly.asset/1`): kind, id, seed, sources, outputs, params.
5. [ ] `sha256_file` / `sha256_bytes`; `id` de prévia; serialização JSON estável.
6. [ ] Geração/publicação dos JSON Schemas (em `schemas/`).

### Fase 3 — convenções e helpers
7. [ ] Constantes de convenção: metros, Y-up, 48 kHz, unidades de tempo (ms/s), nomes.
8. [ ] Erros padrão (`thiserror`), resultado alias, códigos de saída `0/1/2`.
9. [ ] Helpers de `--json` (envelope `{ok, data, error}`), `--seed`, TTL.
10. [ ] Sanitização de paths (sem traversal, sem escrita fora do projeto).

## Critérios de completude (Definition of Done)

- [ ] `cargo fmt --check`, `cargo clippy --release -- -D warnings`, `cargo test --release` limpos.
- [ ] Nenhum `unwrap()`/`expect()` em código de produção (só em testes).
- [ ] Manifest ida-e-volta (`serde`) sem perda; JSON Schema gerado e reconciliado.
- [ ] Funções públicas documentadas com exemplo ou teste.
- [ ] Cobertura de teste dos helpers (hash, TTL, path, exit code).
- [ ] Sem dependências além de `serde`, `serde_json`, `sha2`, `thiserror`, `time` (adicionar exige cartão).
