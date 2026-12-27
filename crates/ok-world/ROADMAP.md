# Roadmap — ok-world (`okworld`)

**Missão:** montar níveis/mapas low-poly (`.world.json`) a partir de peças do ok-mesh, com spawns, áreas e colisores, além de checagens e prévia top-down/iso.

**Depende de:** ok-core, ok-preview, ok-mesh (para os `.glb` das peças).

## Passo a passo

### Fase 1 — layout e build
1. [ ] Schema `.world.json` v1: terreno/grid, instâncias (asset + transform), spawns, áreas, colisores, metadados.
2. [ ] `build`: resolver assets, validar referências, gerar cena glTF (nós/instâncias) + `world.manifest.json`.

### Fase 2 — checagens e prévia
3. [ ] `check --json`: assets ausentes, spawns inválidos, peças fora dos limites, ids duplicados, áreas alcançáveis (floodfill simples).
4. [ ] `shot --top --iso --ttl 600 --json`: PNG top-down (com grade/legenda) + iso via ok-preview.

### Fase 3 — produto e agente
5. [ ] Exemplos em `examples/world/` + skill `ok-world` com rubrica.
6. [ ] Integração no `okpoly` (CLI) e no studio (World View — cartão à parte).

## Critérios de completude (Definition of Done)

- [ ] Gates: fmt, clippy `-D warnings`, `cargo test --release`.
- [ ] Cena `.glb` gerada abre no Blender/Godot headless.
- [ ] `check` pega erros plantados nas fixtures (spawn fora, asset faltando, id duplicado).
- [ ] `shot` top-down legível (escala, norte/grade) e iso dentro do TTL.
- [ ] Determinismo: mesmo `.world.json` + seed → mesmo hash/manifest.
- [ ] Skill `ok-world` cobre criar → check → shot → corrigir.
