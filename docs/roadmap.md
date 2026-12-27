# Roadmap (visão macro)

> O passo a passo detalhado de cada aplicação fica no `ROADMAP.md` e no `KANBAN.md` **dentro da própria pasta**
> (`crates/ok-core/`, `crates/ok-audio/`, `crates/ok-mesh/`, …, `studio/`, `skills/`).
> Como o Glimmer executa os cartões: [`build-playbook.md`](build-playbook.md).

## Fase 0 — Esqueleto (atual)

- [x] Monorepo criado (`README.md`, `docs/`, pastas de crates, `studio/`, `skills/`).
- [x] Contratos das ferramentas documentados.
- [ ] `Cargo.toml` do workspace + crates mínimas (lib vazia + `--help`).
- [ ] Script `just` / `mise` com tarefas padrão (`test`, `fmt`, `lint`, `serve`).

**Aceite:** `cargo check` no workspace vazio; `okpoly --help` lista os subcomandos.

## Fase 1 — Prévia + Áudio

- [ ] `ok-preview` (`okshot`): store por hash, TTL 600 s, servidor HTTP, gc.
- [ ] `ok-audio` v0: DSL básica (osciladores, ADSR, filtro simples, sequencer), render WAV/OGG.
- [ ] `analyze` (pico, RMS, LUFS, clipping, silêncio, ataque, centroide) e `shot` (waveform + espectrograma).
- [ ] Saída WAV 48 kHz + OGG Vorbis; `--export flac|mp3|mid` opcional; validação com `ffprobe`/`sox`.
- [ ] 10 SFX e 2 loops de exemplo em `examples/audio/`.
- [ ] Skill `ok-audio` + rubrica.
- [ ] Studio: tela Audio Lab (player + waveform + sliders).

**Aceite:** o agente cria um SFX aceitável em ≤ 3 iterações usando só CLI + imagens + rubrica.

## Fase 2 — Malhas

- [ ] `ok-mesh` v0: primitivas + transformações + extrusão + CSG básico → glTF 2.0 `.glb` (PBR, cores por vértice).
- [ ] Validação `gltf-validator` + smoke test de import no Blender (headless) e Godot.
- [ ] Export opcional `.fbx`, `.usd`, `.obj`+`.mtl`.
- [ ] `stats` (tris, bbox, manifold, partes soltas, simetria) e `shot` multi-ângulo.
- [ ] 5 modelos de exemplo (lâmpada, árvore, moeda, baú, personagem-cápsula).
- [ ] Skill `ok-mesh` + rubrica.
- [ ] Studio: Mesh Viewer (Three.js, órbita, wireframe, rebuild).
- [ ] Renderizador headless (wgpu/Bevy ou Three.js via headless Chrome).

**Aceite:** agente modela um objeto low-poly legível com ≤ 1500 tris em ≤ 3 iterações.

## Fase 3 — Mundo + Animação + integração

- [ ] `ok-world` v0: layout, instâncias, spawns, colisores; `shot` top-down/iso; `check`.
- [ ] `ok-anim` v0: keyframes/easing; animações glTF + sprite sheet PNG + atlas JSON; checagem de loop.
- [ ] `okpoly pack`: `.okpoly` com manifest + hashes + assets em formatos padrão.
- [ ] `okpoly export --target unity|godot|unreal|blender` (presets de importação e conversões `.fbx`/`.usd` quando pedido).
- [ ] `examples/game-*`: 2 mini-games de exemplo usando os assets gerados.

**Aceite:** um mini-game de exemplo é montado só com assets do okpoly e empacotado.

## Fase 4 — Expansão

- [ ] `ok-tex` v0 (paletas/materiais procedurais).
- [ ] `ok-registry` v0 (catálogo local).
- [ ] `oktest` (playtest headless) e `okui` (capturas/auditoria).
- [ ] Skills restantes e `okpoly skills`.

## Critérios de pronto (todas as fases)

- `cargo fmt`, `cargo clippy -D warnings`, `cargo test` verdes.
- Saídas em formato padrão abertos e validadas (`gltf-validator`, `ffprobe`/`sox`, import Blender/Godot).
- Schema publicado em `schemas/` e coberto por teste.
- Exemplo reproduzível em `examples/`.
- Skill atualizada com comandos e rubrica.
- Nada de assets proprietários.
