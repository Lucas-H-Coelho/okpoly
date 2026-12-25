# ok-mesh (`okmesh`)

Modelagem 3D low-poly por código: DSL `.mesh.json` (primitivas, transformações, CSG, extrusões, paleta) → glTF/GLB, estatísticas e renders multi-ângulo temporários para a IA criticar.

```
okmesh build lamp.mesh.json --out lamp.glb --json
okmesh stats lamp.glb --json
okmesh shot lamp.glb --views front,side,top,iso --ttl 600 --json
okmesh serve
```

Ver [`docs/tools.md`](../../docs/tools.md#ok-mesh--okmesh).
