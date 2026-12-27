# okpoly

Monorepo de ferramentas **code-first** para criar **jogos low-poly** com **IA local**: cada asset nasce de um código/DSL em texto, é compilado por uma CLI, medido, "fotografado" para a IA avaliar (prévia temporária) e exibido numa UI web para o humano mexer.

> **Estado:** esqueleto/design. As crates ainda não têm código — este README e `docs/` definem o contrato de cada peça, o fluxo de trabalho e o que esperar das primeiras versões.

## A ideia

Modelos locais escrevem texto muito bem e enxergam imagens, mas hoje são "cegos" para o resultado do próprio trabalho: não sabem se um som ficou bom, se um modelo 3D está feio, se uma animação está travando. O okpoly fecha esse loop com ferramentas pequenas e determinísticas:

1. a IA escreve um arquivo de texto (DSL);
2. a CLI compila para o formato final (WAV/OGG, glTF, PNG…);
3. `analyze` devolve métricas em JSON e `shot` tira imagens temporárias (render 3D, waveform, espectrograma, mapa top-down…);
4. a IA olha as imagens + números, compara com a rubrica, corrige e repete;
5. o humano abre a UI web (`studio`) para ver, ajustar e salvar o resultado.

## Ferramentas

| Ferramenta | Crate / binário | Faz | A IA "vê" através de |
|---|---|---|---|
| **ok-preview** | `okshot` | Barramento de prévias com TTL (10 min) e servidor HTTP local | URLs/paths + metadata das imagens e métricas |
| **ok-audio** | `okaudio` | Música e efeitos por código (síntese, padrões, ADSR, filtros, efeitos) | waveform, espectrograma e métricas (LUFS, clipping, BPM, etc.) |
| **ok-mesh** | `okmesh` | Modelagem 3D low-poly por código (primitivas, CSG, extrusões, paleta) → glTF | renders multi-ângulo + estatísticas (tris, bbox, manifold, simetria) |
| **ok-world** | `okworld` | Níveis/mapas a partir de primitivas/instâncias + spawns, colisores | vista top-down, vista 3D e checagens de jogabilidade |
| **ok-anim** | `okanim` | Animações por código (keyframes, procedural, easing) → glTF | sprite sheet/frames + estatísticas de loop e root motion |
| **ok-tex** | `oktex` | Texturas, paletas e materiais procedurais (opcional no low-poly) | preview em esfera/plano + histograma |
| **ok-registry** | `okregistry` | Catálogo local de assets (hash, tags, previews, busca) | busca e listagem estruturada |
| **ok-cli** | `okpoly` | CLI umbrella que reúne tudo (+ empacotar `.okpoly`) | `--json` em todos os comandos |
| **ok-core** | (lib) | Manifest, sha256, schemas, tipos comuns, TTL de preview | — |
| **studio** | (web) | UI web única de inspeção/edição (áudio, 3D, mundo, animação) | — (humano) |
| **skills** | (markdown) | Manuais e regras para o agente usar as ferramentas | — |

Planejado para depois: `oktest` (playtest headless) e `okui` (captura/auditoria de UI).

## Como funciona

```
agente de IA (Hermes/OpenCode)
   │  lê as skills e escreve o DSL
   ▼
okpoly audio|mesh|world|… build   ──►  asset final (WAV/OGG, glTF, PNG…)
   │
   ├─ analyze --json            ──►  métricas (números)
   ├─ shot --ttl 600            ──►  ok-preview (PNG + URL temporária)
   ▼
IA critica (rubrica) e itera o DSL até passar
   │
   ▼
studio (web) — humano visualiza, ajusta, aprova
   │
   ▼
okpoly pack  ──►  pacote .okpoly do jogo
```

## Estrutura do repositório

```
okpoly/
├── README.md
├── docs/                # arquitetura, ferramentas, workflow, roadmap, skills
├── crates/
│   ├── ok-core/         # lib: manifest, hash, schemas, tipos comuns
│   ├── ok-preview/      # ok-preview: barramento de prévia (okshot)
│   ├── ok-audio/        # ok-audio (okaudio)
│   ├── ok-mesh/         # ok-mesh (okmesh)
│   ├── ok-world/        # ok-world (okworld)
│   ├── ok-anim/         # ok-anim (okanim)
│   ├── ok-tex/          # ok-tex (oktex)
│   ├── ok-registry/     # ok-registry (okregistry)
│   └── ok-cli/          # CLI umbrella okpoly
├── cli/                 # exemplos/instalação do binário okpoly
├── KANBAN.md            # kanban global de épicos (fluxo do Glimmer em docs/build-playbook.md)
├── studio/              # UI web (Poly Studio) — com ROADMAP.md e KANBAN.md próprios
├── skills/              # skills do agente — com ROADMAP.md e KANBAN.md próprios
├── schemas/             # JSON Schemas das DSLs e manifests
├── examples/            # projetos de exemplo (mini-games e assets)
├── data/                # (IGNORADO pelo git) projetos locais: data/<ferramenta>/<projeto>/<asset>/
└── tests/fixtures/      # fixtures pequenas e legais
```

### `data/` — onde os projetos vivem (local, fora do GitHub)

Os projetos escritos pelo agente ficam em `data/<ferramenta>/<projeto>/<asset>/`, por exemplo
`data/ok-audio/primeiro_projeto/explosion_1/` com `explosion.aok` (fonte), `explosion.wav`/`.ogg`
(gerados) e `manifest.json`. O `.gitignore` ignora `data/*` (só o `data/README.md` é versionado).
Prévias temporárias ficam em `~/.cache/okpoly/previews/`.

## Formatos (interoperabilidade)

Todo asset de saída usa **formato padrão aberto**, para abrir em Blender, Godot, Unreal, Unity (com importador), Three.js, DAWs etc. O `.okpoly` é apenas um contêiner com esses arquivos + `manifest.json`.

| Tipo | Saída canônica | Opcional |
|---|---|---|
| Modelo 3D / cena | **glTF 2.0 `.glb`** (PBR, cores por vértice) | `.fbx`, `.usd`, `.obj`+`.mtl` |
| Animação | animações glTF + **PNG sprite sheet + atlas JSON** | `.fbx`, GIF/WebM |
| Textura | **PNG** (sRGB) + KTX2/Basis | WebP/JPEG |
| Áudio | **WAV 48 kHz** (mestre) + **OGG Vorbis** | FLAC, MP3, **MIDI** |
| UI | HTML/CSS/JS + TTF/WOFF2 | WebM/MP4 |

O `--export <formato>` de cada ferramenta cobre os formatos extras (ex.: `--format fbx` para Unity/Unreal). Detalhes e regras técnicas em [`docs/formats.md`](docs/formats.md).

## Convenções (todas as ferramentas)

- **Todo comando** tem `--help` com exemplos e `--json` com saída estável para máquina.
- **Determinismo:** `--seed N`; mesma entrada + seed → mesmo hash de saída.
- **Códigos de saída:** `0` ok · `1` erro de execução · `2` erro de uso/validação.
- **Prévias efêmeras:** `okshot` com TTL padrão de 600 s (10 min) e cache em `~/.cache/okpoly/previews`.
- **Saída curta:** comandos devolvem resumo + JSON, nunca despeja arquivo gigante no contexto do agente.
- **Sem assets de terceiros:** tudo procedural ou com licença compatível.
- **Versões pinadas:** Rust/Cargo workspace e documentação local das libs usadas.

## O que esperar

- **Fase 0 (agora):** esqueleto + contratos documentados (este README e `docs/`).
- **Fase 1:** `ok-preview` (`okshot`) + `ok-audio` v0 (gerar 10 SFX e 2 loops, com análise + espectrograma + UI simples).
- **Fase 2:** `ok-mesh` v0 (modelos low-poly → glTF, render multi-ângulo, stats, viewer web).
- **Fase 3:** `ok-world` + `ok-anim` mínimos e integração no pacote `.okpoly`.
- **Fase 4:** `oktex`, `ok-registry`, `oktest` e loop completo de criação de jogo pelo agente.

Detalhes em [`docs/`](docs/README.md).

## Licença

MIT.
