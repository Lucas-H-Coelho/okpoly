# Roadmap — ok-cli (`okpoly`)

**Missão:** binário único `okpoly` com subcomandos para todas as ferramentas, envelope `--json`, códigos de saída e empacotamento `.okpoly`.

**Depende de:** ok-core + crates das ferramentas (cada subcomando é ligado quando a crate fica pronta).

## Passo a passo

### Fase 1 — esqueleto da CLI
1. [ ] Binário `okpoly` com `clap`: `--help`, `--version`.
2. [ ] Envelope `--json` `{ok, data, error}` e exit codes `0/1/2`; `--seed` global.
3. [ ] Subcomandos `audio`, `mesh`, `world`, `anim`, `tex`, `registry`, `shot` (ligados progressivamente).

### Fase 2 — jogo
4. [ ] `okpoly validate <game>` (DSL do jogo).
5. [ ] `okpoly pack <game>` → `.okpoly` (zip + manifest + hashes; assets só em formatos padrão).
6. [ ] `okpoly export --target unity|godot|unreal|blender <game>`; `okpoly serve` (studio + previews); `okpoly skills`.

### Fase 3 — qualidade
7. [ ] Testes de CLI (help de todo subcomando com exemplo, `--json`, exit code, erros).
8. [ ] Skill `okpoly-pack`; integração com `just` (`just test`).

## Critérios de completude (Definition of Done)

- [ ] Gates: fmt, clippy `-D warnings`, `cargo test --release`.
- [ ] Todo subcomando tem `--help` com exemplo copiável e suporta `--json`.
- [ ] Exit codes 0/1/2 corretos; erros de validação acionáveis e sem panic.
- [ ] `pack` gera `.okpoly` reproduzível (hash estável) e `export` funciona para os 4 alvos.
- [ ] Skill `okpoly-pack` + testes CLI.
