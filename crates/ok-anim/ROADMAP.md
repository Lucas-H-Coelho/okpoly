# Roadmap — ok-anim (`okanim`)

**Missão:** animações por código (`.anim.json`) → animações glTF e/ou sprite sheet + atlas JSON, com frames temporários para a IA validar loop e movimento.

**Depende de:** ok-core, ok-preview, ok-mesh (opcional para preview).

## Passo a passo

### Fase 1 — DSL e bake
1. [ ] Schema `.anim.json` v1: trilhas (translation/rotation/scale), keyframes, easing, procedural (seno/spring), eventos.
2. [ ] Bake → animações glTF (nós/skin simples) com duração/canais consistentes.

### Fase 2 — 2D e prévia
3. [ ] Export sprite sheet PNG + atlas JSON (grade/frames) + preview GIF/WebM (opcional).
4. [ ] `shot --frames 8 --ttl 600 --json`: grade de frames + métricas (duração, loop ok, root motion, drift) via ok-preview.

### Fase 3 — produto e agente
5. [ ] Exemplos (`walk`, `bounce`, `spin`) + skill `ok-anim` + testes.

## Critérios de completude (Definition of Done)

- [ ] Gates: fmt, clippy `-D warnings`, `cargo test --release`.
- [ ] Animação glTF importa no Blender/Godot headless.
- [ ] Loop sem emenda visível/salto (métrica de seam passa na rubrica).
- [ ] Atlas JSON coerente com o PNG (nº de frames/tamanhos).
- [ ] Determinismo por seed; `shot` com grid de frames válido dentro do TTL.
- [ ] Skill `ok-anim` cobre criar → shot → corrigir loop.
