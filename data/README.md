# data/ — projetos locais (IGNORADO pelo Git)

Tudo dentro de `data/` é **local** e fica fora do GitHub (veja o `.gitignore`).
Apenas este README é versionado.

## Estrutura

```
data/
  <ferramenta>/
    <projeto>/
      <asset>/
        <asset>.<dsl>        # fonte escrito pelo agente (ex.: explosion.aok)
        <asset>.<formato>    # saída gerada (ex.: explosion.wav, explosion.ogg, explosion.glb)
        manifest.json        # hash, seed, fontes, saídas
```

Ferramentas: `ok-audio`, `ok-mesh`, `ok-world`, `ok-anim`, `ok-tex`.

## Exemplo

```
data/ok-audio/primeiro_projeto/explosion_1/
  explosion.aok
  explosion.wav
  explosion.ogg
  manifest.json
```

## Relação com as prévias

Prévias temporárias (como as imagens de `shot`/`analyze`) ficam em
`~/.cache/okpoly/previews/` e expiram por TTL — não vão nem para `data/` nem para o Git.
Salvar uma prévia no projeto é ação explícita (ex.: `okpoly ... --keep`).

## Como os comandos usam isso

- Os comandos recebem o caminho do projeto/asset (ex.: `data/ok-audio/primeiro_projeto/explosion_1`).
- Por padrão, o `build` grava a saída ao lado do DSL nessa pasta e cria/atualiza o `manifest.json`.
- Tudo em `data/` pode ser apagado/regerado a partir do DSL — mas não é artefato público do repositório.
