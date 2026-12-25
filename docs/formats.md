# Formatos e interoperabilidade

Regra do okpoly: **o formato-semente (DSL) é nosso, mas o formato de saída tem de ser padrão aberto**. Qualquer asset gerado deve abrir no Blender, Godot, Unreal, Unity (com o devido importador), Three.js, editores de áudio/DAW etc. O pacote `.okpoly` é apenas um contêiner de arquivos nesses padrões + um `manifest.json`.

## Três camadas de formato

| Camada | Formato | Para quem | Observação |
|---|---|---|---|
| **Fonte** | DSL em JSON (`.aok`, `.mesh.json`, `.world.json`, …) | IA + ferramentas | Versionável, validável por schema; não é entregue aos engines |
| **Entrega (canônico)** | Padrões abertos (glTF, PNG, WAV, OGG…) | Engines, Blender, DAWs, editores | Saída padrão de todo `build` |
| **Prévia** | PNG/GIF/WebM temporários + JSON de métricas | IA (visão) + humano no studio | TTL de 10 min; nunca é o asset final |

## Matriz por ferramenta

| Ferramenta | Saída canônica | Compatível com | Export opcional |
|---|---|---|---|
| **ok-mesh** | **glTF 2.0 `.glb`** (PBR metallic-roughness, cores por vértice/paleta) | Blender, Godot (nativo), Unreal 5 (Interchange/glTF), Three.js, Babylon, Unity (via glTFast/UnityGLTF) | `.fbx` (Unity/Unreal/Maya nativo), `.obj`+`.mtl` (legado/CAD), `.usd`/`.usda` (Unreal/Omniverse) |
| **ok-anim** | **animações glTF** (nós, skin, morph) + **PNG sprite sheet + atlas JSON** | Blender, Godot, Unreal, Unity (via glTF), engines 2D | GIF/WebM/MP4 de prévia; `.fbx` com animação |
| **ok-world** | **glTF de cena** (nós/instâncias dos `.glb`) + `world.json` de metadados | Todos os engines acima; abre no Blender | cena `.usd`/`.fbx` |
| **ok-audio** | **WAV PCM 16/24-bit 48 kHz** (mestre) e **OGG Vorbis** | WAV: todos. OGG: Godot, Unreal, Unity, DAWs | FLAC, MP3, **MIDI** (música/padrões). Prévia: waveform/espectro PNG |
| **ok-tex** | **PNG** (sRGB/linear) + **KTX2/Basis** opcional | Blender, Godot, Unreal, Unity, web | JPEG/WebP para web |
| **ok-ui** | **HTML/CSS/JS** puro, fontes TTF/WOFF2 | Navegador, Godot/Unity/Unreal (UI) | WebM/MP4 |
| **okpoly (jogo)** | `.okpoly` = zip com `manifest.json` + `assets/` **só em formatos padrão** | Qualquer engine: importar `assets/` | `okpoly export --target unity\|godot\|unreal\|blender` |

## Compatibilidade por engine

| Engine | glTF 2.0 | FBX | OGG | Observação |
|---|---|---|---|---|
| **Blender** | nativo | nativo | via FFmpeg | melhor caso; `.glb` com animação e vertex colors funciona |
| **Godot 4** | nativo | via FBX2glTF | nativo | glTF é a lingua franca do engine |
| **Unreal 5** | via Interchange (plugin) | nativo | nativo | `.fbx`/`.usd` é mais confortável; glTF funciona |
| **Unity** | **não nativo** (precisa de glTFast/UnityGLTF) | nativo | nativo | por isso `.fbx` é export opcional importante |
| **DAWs** | — | — | OGG/FLAC/MP3 | MIDI é o padrão para composição; WAV para samples |
| **Three.js / Babylon** | nativo | não | nativo | usado pelo studio |

## Regras técnicas dos formatos canônicos

**glTF 2.0 (modelos, animação, cena)**
- Unidades em **metros** (1 unidade = 1 m), eixo **Y-up**, mão direita (Blender converte Z-up na importação).
- Materiais **PBR metallic-roughness** apenas, sem extensões proprietárias.
- Cores por vértice (`COLOR_0`) para low-poly sem textura; texturas PNG/KTX2, cor base em sRGB.
- Sem Draco/Meshopt por padrão; `--compress` opcional (exige plugin no engine).
- Nós com nomes limpos, pivô na origem/base, escala aplicada.
- Colisores como malhas separadas com prefixo `col_`.
- Todo `.glb` passa no **glTF-Validator** da Khronos nos testes.

**Áudio**
- WAV 48 kHz sem clipping (pico ≤ −1 dBFS); SFX ~−16 LUFS, música ~−14 a −16 LUFS.
- Distribuição em OGG Vorbis (~q6); FLAC/MP3/MIDI opcionais.
- Loops com pontos de loop declarados no JSON de metadata.

**Imagem / vídeo**
- PNG 8-bit sRGB; KTX2/Basis opcional.
- Vídeo: WebM (VP9/AV1) e MP4 (H.264); alpha só em WebM.

**Texto / DSL**
- JSON UTF-8 com JSON Schema versionado em `schemas/`.
- `manifest.json` do `.okpoly` registra SHA-256, seed, dependências e versão do schema.

## Implicações

1. Nenhum formato proprietário como saída; o `.okpoly` é contêiner de padrões.
2. Cada ferramenta ganha `--export <formato>` para `.fbx`, `.usd`, `.obj`, `.mp3`, `.mid` etc.
3. Testes de interoperabilidade obrigatórios: `gltf-validator`, import headless no Blender (`bpy`) e Godot (`--headless`), Three.js no studio, `ffprobe`/`sox` para áudio.
4. Convenções (nomes, eixos, pivôs, escala) vivem em `ok-core` e são usadas por todos os exporters.
5. Prévias continuam próprias e efêmeras (PNG/WebM/GIF + JSON) — não são entregável.
