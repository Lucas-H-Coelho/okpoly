# Roadmap — ok-audio (`okaudio`)

**Missão:** música e efeitos sonoros por código (`.aok`) → WAV/OGG, com análise objetiva e prévia visual (waveform + espectrograma) para a IA avaliar.

**Depende de:** ok-core, ok-preview.

## Passo a passo

### Fase 1 — DSL e render
1. [ ] Schema `.aok` v1 + validação: instrumentos (oscilador, ruído), ADSR, ganho, filtro simples, sequencer/notas, master.
2. [ ] Motor DSP determinístico (48 kHz, mono/estéreo) → WAV 16/24-bit; `--seed`.
3. [ ] Export OGG Vorbis; `--export flac|mp3|mid` (opcional, via cartão próprio).

### Fase 2 — análise e "olho"
4. [ ] `analyze`: duração, pico dBFS, RMS, LUFS, % clipping, silêncio, ataque/decay, centroide espectral, onsets, BPM/tônica estimados, loop seam.
5. [ ] `shot`: waveform PNG + espectrograma PNG via ok-preview (`--ttl`), `--json` com URLs.

### Fase 3 — produto e agente
6. [ ] Presets de SFX (`coin`, `jump`, `explosion`, `powerup`, `hit`, `select`…) e 10 SFX + 2 loops de exemplo em `examples/audio/`.
7. [ ] CLI `okaudio build|sfx|analyze|shot|serve`; `--json` em tudo.
8. [ ] Skill `ok-audio` com rubrica + testes golden (fixtures de análise conferidas).

## Critérios de completude (Definition of Done)

- [ ] Gates: fmt, clippy `-D warnings`, `cargo test --release`.
- [ ] Determinismo: mesma seed + mesmo `.aok` → mesmo hash de saída.
- [ ] WAV e OGG abrem em player/ffprobe; sem clipping por padrão.
- [ ] `analyze --json` confere com fixtures de referência (tolerâncias documentadas).
- [ ] `shot --json` devolve `path`, `url`, `expires_at` válidos (TTL); waveform e espectrograma legíveis.
- [ ] 10 SFX + 2 loops de exemplo passam em build/analyze/shot e na rubrica (ataque < 20 ms para SFX; loop sem clique).
- [ ] Skill `ok-audio` cobre build → analyze → shot → iteração.
