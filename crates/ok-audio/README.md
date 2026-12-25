# ok-audio (`okaudio`)

Música e efeitos por código: DSL `.aok` (osciladores, ruído, ADSR, filtros, efeitos, sequencer), render WAV/OGG, análise (`--json`) e prévia visual (waveform + espectrograma) para a IA avaliar.

```
okaudio build boom.aok --out boom.ogg --seed 7 --json
okaudio analyze boom.ogg --json --wave wave.png --spectro spec.png
okaudio shot boom.ogg --ttl 600 --json
okaudio serve
```

Ver [`docs/tools.md`](../../docs/tools.md#ok-audio--okaudio).
