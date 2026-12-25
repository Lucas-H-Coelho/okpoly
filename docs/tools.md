# Ferramentas

Contrato de cada ferramenta do monorepo. Todas seguem as [convenções](../README.md#convenções-todas-as-ferramentas).

---

## ok-preview / `okshot`

**Papel:** barramento de prévias temporárias. Serve imagens e metadata por TTL.

- **Comandos:** `okshot serve`, `okshot put`, `okshot show <id>`, `okshot gc`, `okshot stat`
- **Entradas:** arquivo(s) PNG/JSON + metadata opcional
- **Saídas:** `id`, `path`, `url`, `expires_at`
- **Armazenamento:** `~/.cache/okpoly/previews/<id>/`
- **Uso típico:** `okshot serve --port 4180 --ttl 600`

---

## ok-audio / `okaudio`

**Papel:** música e efeitos sonoros por código. Resolve o problema de "áudio de IA é feio e sem graça" dando à IA um jeito de escrever síntese/sequência e de **ver** o resultado.

- **DSL:** `.aok` — osciladores, ruído, ADSR, filtros, LFO, delay/reverb, sequencer por passos, padrões, notação musical simples.
- **Comandos planejados:**
  - `okaudio build <file.aok> --out <out.(wav|ogg)> --seed N --json`
  - `okaudio sfx <nome> --preset <preset> --seed N --out <file>`
  - `okaudio analyze <file> --json --wave wave.png --spectro spec.png`
  - `okaudio shot <file> --ttl 600 --json` — cria waveform + espectrograma no preview
  - `okaudio serve` — UI Audio Lab
- **Métricas (`analyze --json`):** duração, pico, RMS, LUFS, clipping %, silêncio %, ataque/decay, centroide espectral, onsets, BPM estimado, tônica estimada, loop seam, número de vozes.
- **Como a IA vê:** imagens (waveform, espectrograma) + números; compara com referências e rubrica.
- **Saída canônica:** WAV PCM 16/24-bit 48 kHz + OGG Vorbis; `--export flac|mp3|mid` opcional. Master sem clipping; loudness alvo na rubrica.
- **UI web:** player, forma de onda, editor de padrões/passos, sliders, A/B contra referência.
- **Bibliotecas prováveis:** `fundsp`/`cpal`/`hound`/`symphonia` (Rust), `web-audio` no studio.

---

## ok-mesh / `okmesh`

**Papel:** modelagem 3D low-poly por código. Resolve o problema de a IA não saber que um modelo está feio: ela escreve o spec, recebe múltiplos renders e métricas, critica e corrige.

- **DSL:** `.mesh.json` — primitivas (box, sphere, cylinder, cone, prism, plane), transformações, arrays, espelhos, CSG (união/subtração/intersecção), extrusões, paleta de cores por face, parâmetros de escala.
- **Comandos planejados:**
  - `okmesh build <file.mesh.json> --out <file.glb> --json`
  - `okmesh stats <file.glb> --json` — tris, bbox, volume, manifold/non-manifold, partes soltas, simetria
  - `okmesh shot <file.glb> --views front,side,top,iso --ttl 600 --json`
  - `okmesh serve` — Mesh Viewer
- **Como a IA vê:** 4+ renders (com grade/escala de humano) + `stats`. Rubrica: silhueta legível, proporção, ≤ orçamento de tris, sem buracos/floating, escala coerente.
- **Saída canônica:** glTF 2.0 (`.glb`), cores por vértice/paleta, sem texturas externas por padrão; validado no `gltf-validator`. Export opcional: `.fbx`, `.usd`, `.obj`+`.mtl`.
- **UI web:** viewer Three.js com órbita, wireframe, isolados, sliders do spec e rebuild.

---

## ok-world / `okworld`

**Papel:** montar o nível/mapa low-poly a partir de peças e instâncias do `okmesh`.

- **DSL:** `.world.json` — terreno/grid, instâncias de assets, posição/rotação/escala, spawns, áreas, colisores, marcadores.
- **Comandos planejados:**
  - `okworld build <file.world.json> --out <dir> --json`
  - `okworld shot <world> --top --iso --ttl 600 --json` — mapa top-down e vista 3D
  - `okworld check <world> --json` — spawns válidos, peças fora dos limites, áreas alcançáveis
  - `okworld serve` — World View
- **Como a IA vê:** imagem top-down (estilo planta) + iso + checagens.
- **Saída canônica:** cena **glTF 2.0 `.glb`** (instâncias dos `.glb` das peças) + `world.json`; export opcional `.usd`/`.fbx`.
- **UI web:** planta 2D arrastável, vista 3D, inspetor de objetos.

---

## ok-anim / `okanim`

**Papel:** animações por código (keyframes/procedural) para objetos e personagens simples.

- **DSL:** `.anim.json` — trilhas de propriedade, easing, loops, procedural (senoides, spring), eventos (passo, impacto).
- **Comandos planejados:**
  - `okanim build <file.anim.json> --out <file.glb|sprite_sheet.png|frames.gif> --json`
  - `okanim shot <anim> --frames 8 --ttl 600 --json`
  - `okanim serve` — timeline simples
- **Como a IA vê:** sprite sheet/grid de frames + métricas (duração, loop ok, root motion, drift).
- **Saída canônica:** animações glTF (`.glb`) + PNG sprite sheet + atlas JSON; export opcional `.fbx`, GIF/WebM/MP4 de prévia.
- **UI web:** timeline, scrub, preview.

---

## ok-tex / `oktex`

**Papel:** texturas, paletas e materiais procedurais (low-poly costuma usar cor sólida, mas às vezes precisa de um padrão/grade/nuvem).

- **DSL:** `.tex.json` — paleta, padrões (grade, ruído, listras), gradientes, shader simples.
- **Comandos planejados:** `oktex build`, `oktex shot` (esfera/plano), `oktex serve`.
- **Saída canônica:** PNG 8-bit (sRGB/linear) + KTX2/Basis opcional; export JPEG/WebP.
- **Como a IA vê:** preview + histograma/tamanho/compressão.

---

## ok-registry / `okregistry`

**Papel:** catálogo local de assets gerados/reutilizáveis.

- **Comandos planejados:** `okregistry add <asset>`, `okregistry list --kind audio|mesh --json`, `okregistry search <termo> --json`, `okregistry show <id>`.
- **Como a IA vê:** resultados JSON com hash, kind, tags, preview disponível.

---

## ok-cli / `okpoly`

**Papel:** binário único com subcomandos agregando as ferramentas e o empacotamento de jogo.

- **Comandos planejados:**
  - `okpoly audio …`, `okpoly mesh …`, `okpoly world …`, `okpoly anim …`, `okpoly tex …`, `okpoly registry …`
  - `okpoly shot …` (ou atalho para `okshot`)
  - `okpoly validate <game>` — valida o DSL do jogo
  - `okpoly pack <game>` — gera `.okpoly` (manifest + assets em formatos padrão + hashes)
  - `okpoly export --target unity|godot|unreal|blender <game>` — organiza os assets padrão para importação (presets/README por engine) e converte extras (`.fbx`/`.usd`) quando pedido
  - `okpoly test --headless <game>` — smoke test (fase posterior)
  - `okpoly serve` — sobe a UI web (studio) e o servidor de previews
  - `okpoly skills` — lista as skills instaladas/versões

---

## studio (UI web)

**Papel:** interface única do humano.

- Telas: **Audio Lab**, **Mesh Viewer**, **World View**, **Anim Preview**, **Registry**.
- Lê/escreve os arquivos DSL do projeto; chama a CLI/servidor local; exibe previews e métricas.
- Também pode "salvar" uma prévia temporária (promovendo-a para o projeto).

---

## Pós-MVP (planejado)

- **`oktest`** — playtest headless: simula entradas, verifica objetivos alcançáveis, mede tempo/colisões, gera relatório + replay.
- **`okui`** — captura de páginas/UI com Playwright, auditoria de contraste/overflow e diff visual.
