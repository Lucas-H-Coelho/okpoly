# studio/ — Poly Studio (UI web)

Interface única para o humano visualizar, ajustar e salvar os assets gerados pelas ferramentas.

## Telas planejadas

- **Audio Lab** — player, waveform, editor de padrões/passos, sliders do DSL `.aok`, A/B.
- **Mesh Viewer** — Three.js: órbita, wireframe, vistas, stats, sliders do `.mesh.json`, rebuild.
- **World View** — planta top-down arrastável + vista 3D.
- **Anim Preview** — timeline e scrub de frames.
- **Registry** — catálogo local de assets.

## Como funciona

- Edita os **mesmos arquivos-fonte** (DSL) que a IA lê; chama a CLI/servidor local para build/shot.
- Roda em `http://127.0.0.1:<porta>` via `okpoly serve`.
- Stack planejada: Vite + TypeScript (+ Three.js e WebAudio nas telas 3D/áudio).

Estado: pasta inicial (sem código ainda).
