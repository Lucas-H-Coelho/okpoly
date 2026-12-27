# Kanban global — okpoly

Épicos e fila macro. O trabalho fino fica nos `KANBAN.md` de cada pasta
(`crates/ok-core/KANBAN.md`, `crates/ok-audio/KANBAN.md`, `studio/KANBAN.md`, …).
Regras do fluxo: [`docs/build-playbook.md`](docs/build-playbook.md).

Colunas: **Backlog → Pronto para fazer → Em andamento → Revisão → Feito** (WIP = 1).

## Backlog

- [ ] **EPIC-4** — ok-mesh (`okmesh`): modelagem low-poly por código, glTF + stats + renders
- [ ] **EPIC-5** — ok-world (`okworld`): níveis, spawns, colisores, top-down/iso
- [ ] **EPIC-6** — ok-anim (`okanim`): animações glTF + sprite sheet
- [ ] **EPIC-7** — ok-tex (`oktex`): texturas/paletas procedurais
- [ ] **EPIC-8** — ok-registry (`okregistry`): catálogo local de assets
- [ ] **EPIC-9** — studio (Poly Studio UI) integrado ao CLI
- [ ] **EPIC-10** — skills completas (ok-audio, ok-mesh, ok-world, …) + `just skill-check`
- [ ] **EPIC-11** — okpoly pack/export (`.okpoly`, alvos de engine)
- [ ] **EPIC-12** — Pós-MVP: oktest (playtest headless), okui

## Pronto para fazer

- [ ] **EPIC-1** — Fundação: workspace Cargo + ok-core (`crates/ok-core/KANBAN.md`)
- [ ] **EPIC-2** — ok-preview / `okshot` (crates/ok-preview)
- [ ] **EPIC-3** — ok-audio / `okaudio` (crates/ok-audio)
- [ ] **EPIC-13** — ok-cli (`okpoly` umbrella) para expor o que já existir

## Em andamento

_(vazio)_

## Revisão

_(vazio)_

## Feito

- [x] **EPIC-0** — Esqueleto do monorepo, contratos e documentação inicial
