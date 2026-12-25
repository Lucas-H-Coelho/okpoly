# ok-cli (`okpoly`)

CLI umbrella: um único binário `okpoly` com subcomandos para todas as ferramentas (`audio`, `mesh`, `world`, `anim`, `tex`, `registry`), além de `validate`, `pack`, `serve` e `skills`.

```
okpoly --help
okpoly audio build boom.aok --out boom.ogg --json
okpoly mesh shot lamp.glb --views iso --ttl 600 --json
okpoly pack examples/game-banana
```

Ver [`docs/tools.md`](../../docs/tools.md#ok-cli--okpoly).
