# Roadmap — ok-tex (`oktex`)

**Missão:** texturas, paletas e materiais procedurais (`.tex.json`) → PNG (sRGB/linear) e KTX2 opcional, com preview para a IA.

**Depende de:** ok-core, ok-preview.

## Passo a passo

1. [ ] Schema `.tex.json` v1: paleta, padrões (grade, listras, ruído com seed), gradientes.
2. [ ] Render PNG 8-bit (sRGB/linear), tamanhos potência de 2; KTX2/Basis opcional.
3. [ ] `shot` (esfera/plano) + histograma/tamanho via ok-preview; `--json`.
4. [ ] Exemplos (grama, pedra, madeira, padrão de equipe) + skill `ok-tex` + testes.

## Critérios de completude (Definition of Done)

- [ ] Gates: fmt, clippy `-D warnings`, `cargo test --release`.
- [ ] PNG válido, determinístico por seed; paleta respeitada (≤ 16 cores por padrão).
- [ ] Preview de esfera/plano dentro do TTL e histograma coerente.
- [ ] Exemplos + skill `ok-tex` + testes (golden).
