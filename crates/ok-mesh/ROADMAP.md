# Roadmap — ok-mesh (`okmesh`)

**Missão:** modelagem 3D low-poly por código (`.mesh.json`) → glTF 2.0 `.glb`, com estatísticas e renders multi-ângulo temporários para a IA criticar.

**Depende de:** ok-core, ok-preview.

## Passo a passo

### Fase 1 — malha e DSL
1. [ ] Schema `.mesh.json` v1 + modelo de malha (posições, normais, cores por vértice, índices).
2. [ ] Primitivas: box, sphere, cylinder, cone, prism, plane; transformações; cor de paleta.
3. [ ] Operações: extrusão, array, espelho, CSG (união/subtração/intersecção).

### Fase 2 — export e validação
4. [ ] Export glTF 2.0 `.glb` PBR metallic-roughness, Y-up, metros, vertex colors; `--seed`.
5. [ ] Validar com `gltf-validator` (Khronos); export opcional `.fbx`, `.usd`, `.obj`+`.mtl`.

### Fase 3 — medir e fotografar
6. [ ] `stats --json`: tris, bbox, volume, manifold/non-manifold, partes soltas, simetria.
7. [ ] `shot --views front,side,top,iso --ttl 600 --json`: render multi-ângulo com grade/escala via ok-preview.

### Fase 4 — produto e agente
8. [ ] Exemplos: `lamp`, `tree`, `coin`, `chest`, `capsule` em `examples/mesh/`.
9. [ ] Skill `ok-mesh` com rubrica; smoke test de import headless no Blender e Godot.
10. [ ] Viewer web (studio) — pode vir depois como cartão próprio.

## Critérios de completude (Definition of Done)

- [ ] Gates: fmt, clippy `-D warnings`, `cargo test --release`.
- [ ] `.glb` passa no `gltf-validator`; abre headless no Blender e no Godot.
- [ ] Determinismo (mesmo `.mesh.json` + seed → mesmo hash).
- [ ] `stats` coerente com a malha; detecta non-manifold e partes soltas em fixtures.
- [ ] 5 modelos de exemplo em `examples/mesh/` dentro do orçamento (≤ 1500 tris para cenário; ≤ 5000 personagem).
- [ ] `shot` devolve 4 imagens via ok-preview com URLs válidas e expiração.
- [ ] Skill `ok-mesh` com rubrica (silhueta legível, proporção, sem floating/buracos).
