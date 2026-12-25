# Arquitetura

## Visão

```mermaid
flowchart LR
    A[Agente de IA local\nHermes / OpenCode] -->|lê| S[skills/]
    A -->|escreve| DSL[DSL em texto\n.aok / .mesh.json / .world.json]
    DSL --> CLI[okpoly CLI\nsubcomandos por ferramenta]

    subgraph Cores["Crates Rust (todo o núcleo)"]
        AUD[ok-audio\n.síntese e análise]
        MSH[ok-mesh\nCSG, malhas, stats]
        WLD[ok-world\nlayout e checagens]
        ANM[ok-anim\nkeyframes/procedural]
        TEX[ok-tex\nmateriais procedurais]
        REG[ok-registry\ncatálogo local]
        PREV[ok-preview\nTTL + servidor HTTP]
        CORE[ok-core\nmanifest, hash, schemas]
    end

    CLI --> Cores
    CLI -->|build| OUT[assets finais\nWAV/OGG, GLB, PNG]
    CLI -->|analyze| MET[JSON de métricas]
    CLI -->|shot| PREV
    PREV -->|URLs temporárias| A
    MET --> A
    OUT --> STUDIO[studio — UI web]
    PREV --> STUDIO
    STUDIO -->|edita o mesmo DSL| DSL
```

## Fluxo de dados resumido

1. O agente lê uma skill e escreve um arquivo-fonte em texto no projeto do jogo.
2. `okpoly <tool> build` compila o texto em asset (determinístico por `--seed`).
3. `okpoly <tool> analyze` devolve JSON com métricas objetivas.
4. `okpoly <tool> shot` grava PNG(s) no `ok-preview` com TTL e devolve `path`, `url` e `expires_at`.
5. O agente visualiza as imagens e compara com a rubrica; se necessário, edita o DSL e repete.
6. O humano usa o `studio` para ver/ajustar; as edições alteram o mesmo DSL.
7. `okpoly pack` gera o pacote `.okpoly` com manifest e hashes SHA-256.

## Formatos e exportadores

Os assets de entrega usam **somente formatos abertos padrão** (ver [formats.md](formats.md)):

| Asset | Canônico | Export opcional |
|---|---|---|
| Modelo/cena 3D | glTF 2.0 `.glb` | `.fbx`, `.usd`, `.obj`+`.mtl` |
| Animação | glTF animations + sprite sheet PNG + atlas JSON | `.fbx`, GIF/WebM |
| Textura | PNG + KTX2/Basis | JPEG/WebP |
| Áudio | WAV 48 kHz + OGG Vorbis | FLAC, MP3, MIDI |

- **Exportadores** ficam em `ok-core` (convenções de eixo/escala/nomes, validadores) e cada crate implementa o seu `--export`/`--format`.
- **Validação obrigatória:** `gltf-validator` (Khronos) nos `.glb`; import headless no Blender e Godot; `ffprobe`/`sox` no áudio.
- O pacote `.okpoly` é um zip com `manifest.json` + `assets/` apenas com esses formatos; `okpoly export --target unity|godot|unreal|blender` organiza a pasta de importação.

## Onde os projetos vivem (`data/`)

Os projetos gerados pelo agente/humano ficam em `data/`, **ignorado pelo Git** (apenas `data/README.md` é versionado):

```
data/<ferramenta>/<projeto>/<asset>/
    <asset>.<dsl>        # fonte (ex.: explosion.aok)
    <asset>.<formato>    # saída (ex.: explosion.wav, explosion.ogg, explosion.glb)
    manifest.json        # hash, seed, fontes e saídas
```

Exemplo: `data/ok-audio/primeiro_projeto/explosion_1/`.
Os comandos recebem esse caminho e gravam a saída ao lado do DSL; prévias temporárias continuam em `~/.cache/okpoly/previews/`.

## Workspace Cargo (planejado)

```
Cargo.toml            [workspace] members = crates/*
crates/ok-core         tipos, manifest, sha256, paths, TTL helpers
crates/ok-preview      ok-preview: store + HTTP server + gc
crates/ok-audio        ok-audio: DSP/síntese, render, análise, shot (espectro)
crates/ok-mesh         ok-mesh: DSL → malha → glTF, stats, render (shot)
crates/ok-world        ok-world: layout, instâncias, spawns, colisores
crates/ok-anim         ok-anim: animação → glTF/sprite; frames
crates/ok-tex          ok-tex: texturas procedurais/paletas
crates/ok-registry     ok-registry: índice local de assets
crates/ok-cli          binário `okpoly` (subcomandos agregam as crates)
```

Decisões:

- Um único binário `okpoly` evita o agente aprender vários executáveis; subcomandos espelham as crates.
- As crates de ferramenta não dependem de HTTP; o `ok-preview` é quem serve/expira as prévias.
- Nada de renderização dentro do núcleo de áudio/malha; "shot" é uma operação separada e opcional.

## Prévisualização efêmera (`ok-preview`)

- Cada prévia é um arquivo + `meta.json` em `~/.cache/okpoly/previews/<sha256>/`.
- Identificador `id = sha256(asset_hash + view + parâmetros)`; mesma entrada reaproveita.
- TTL padrão: **600 s** (10 min), configurável por `--ttl`. Expiração preguiçosa + `okshot gc`.
- Servidor local: `okshot serve` (HTTP em `127.0.0.1:4180`, prefixo `/p/<id>`).
- O `--json` de `shot` devolve: `id`, `path`, `url`, `expires_at` e `meta` (métricas do render).

## Determinismo e hashing

- Toda geração usa `--seed` (default fixo e registrado no manifest).
- O `ok-core` define o manifest comum:

```json
{
  "schema": "okpoly.asset/1",
  "kind": "audio|mesh|world|anim|tex",
  "id": "boom",
  "seed": 42,
  "sources": [{"path": "boom.aok", "sha256": "…"}],
  "outputs": [{"path": "boom.ogg", "sha256": "…", "bytes": 18342}],
  "params": {}
}
```

- O mesmo hash de saída é o gate de “determinismo” nos testes (golden).

## Studio (UI web)

- Aplicação única (`studio/`, Vite + TypeScript) que fala com um servidor local (`okpoly serve`, script `studio`).
- Telas: Audio Lab, Mesh Viewer, World View, Anim Preview, Asset Registry.
- Edita os mesmos arquivos-fonte do DSL e dispara os mesmos comandos CLI via HTTP.
- Estética: "Poly Studio" — interface enxuta e escura, focada em inspeção e iteração.

## Segurança e limites

- Comandos de ferramenta só leem/escrevem dentro do projeto/workspace informado.
- Tamanho de imagem/render e tempo de execução limitados (defaults saneados).
- Nada de rede externa no build core; apenas o registry local.
- Previews são locais e temporárias por padrão; salvar é ação explícita do humano.
