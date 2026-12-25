# ok-world (`okworld`)

Níveis/mapas low-poly: DSL `.world.json` (instâncias, spawns, áreas, colisores), build, checagens de jogabilidade e prévia top-down/iso.

```
okworld build level.world.json --out out/ --json
okworld shot out/ --top --iso --ttl 600 --json
okworld check out/ --json
okworld serve
```

Ver [`docs/tools.md`](../../docs/tools.md#ok-world--okworld).
