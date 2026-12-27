# Roadmap — studio (Poly Studio UI)

**Missão:** UI web única para o humano visualizar, ajustar e salvar assets, editando os mesmos DSLs que o agente usa e chamando a CLI/servidor local.

**Depende de:** ok-cli (`okpoly serve`), ok-preview, crates das ferramentas.

## Passo a passo

### Fase 1 — base
1. [ ] Esqueleto Vite + TypeScript, tema escuro “Poly Studio”, roteamento (Audio, Mesh, World, Anim, Registry).
2. [ ] Integração com `okpoly serve` (mesma origem local), carregar/exibir previews de ok-preview.

### Fase 2 — telas
3. [ ] **Audio Lab**: player, waveform, editor de parâmetros do `.aok`, rebuild, salvar.
4. [ ] **Mesh Viewer**: Three.js (órbita, wireframe, stats, vista frontal/lateral), sliders do `.mesh.json`, rebuild.
5. [ ] **World View**: planta top-down + vista 3D + inspetor.
6. [ ] **Anim Preview** (timeline/frames) e **Registry** (busca).

### Fase 3 — qualidade
7. [ ] “Salvar prévia” promove preview temporária para o projeto; feedback de erro de validação.
8. [ ] Playwright básico (abre, renderiza preview, rebuild) + testes.

## Critérios de completude (Definition of Done)

- [ ] Sem CDN externo; roda em `127.0.0.1` via `okpoly serve`.
- [ ] Editar no studio grava o mesmo DSL que a IA lê; rebuild executa a mesma CLI.
- [ ] Cada tela carrega exemplo real (do `examples/`).
- [ ] Erros de validação aparecem para o humano de forma clara.
- [ ] Playwright verde; `bun run typecheck` / lint limpos.
