# Kanban — ok-audio

Regras: [`../../docs/build-playbook.md`](../../docs/build-playbook.md). WIP = 1.

## Backlog
- [ ] **AUD-3** — OGG Vorbis (+ `--export flac|mp3|mid`) → aceite: ffprobe valida
- [ ] **AUD-4** — `analyze --json` (pico, RMS, LUFS, clipping, silêncio, ataque, centroide, onsets, BPM/tônica, loop) → aceite: fixtures
- [ ] **AUD-5** — `shot` waveform + espectrograma via ok-preview (`--ttl`) → aceite: 200 + URLs no JSON
- [ ] **AUD-6** — CLI `build|sfx|analyze|shot|serve`, presets e 10 SFX + 2 loops em `examples/audio/` → aceite: todos passam
- [ ] **AUD-7** — skill `ok-audio` + rubrica + testes golden → aceite: skill-check verde

## Pronto para fazer
- [ ] **AUD-3** — OGG Vorbis (+ `--export flac|mp3|mid`) → aceite: ffprobe valida

## Em andamento
_(vazio)_

## Revisão
_(vazio)_

## Feito
- [x] **AUD-1** — schema `.aok` v1 (oscilador, ruído, ADSR, ganho, filtro, sequencer) + validador → aceite: exemplos válidos e inválidos rejeitados
- [x] **AUD-2** — motor DSP determinístico 48 kHz → WAV 16/24-bit → aceite: seed fixa = mesmo hash

## Bloqueios
_(vazio)_
