# ok-anim (`okanim`)

Animações por código: DSL `.anim.json` (keyframes, easing, procedural, eventos) → glTF/sprite sheet/frames; prévia para a IA checar loop e root motion.

```
okanim build walk.anim.json --out walk.glb --json
okanim shot walk.glb --frames 8 --ttl 600 --json
okanim serve
```

Ver [`docs/tools.md`](../../docs/tools.md#ok-anim--okanim).
