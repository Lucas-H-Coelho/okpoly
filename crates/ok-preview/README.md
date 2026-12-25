# ok-preview (`okshot`)

Barramento de prévias temporárias: armazena imagens/metadata por hash em `~/.cache/okpoly/previews/`, serve por HTTP local (`/p/<id>`) e expira por TTL (padrão 600 s).

```
okshot serve --port 4180 --ttl 600
okshot put render.png --meta stats.json --json
okshot gc
```

Ver [`docs/tools.md`](../../docs/tools.md#ok-preview--okshot).
