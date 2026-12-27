# Roadmap — skills

**Missão:** manuais de operação para o Glimmer usar cada ferramenta com regras, rubrica e checklist de aceite.

**Depende de:** cada skill é escrita junto/com a ferramenta correspondente.

## Passo a passo

1. [ ] Template `SKILL.md` + skill `okpoly-overview` (visão geral, fluxo, regras R1–R8).
2. [ ] `okshot` + `ok-audio` (com rubrica de SFX/música).
3. [ ] `ok-mesh` (rubrica: silhueta, orçamento de tris, manifold).
4. [ ] `ok-world`, `ok-anim`, `ok-tex`, `ok-registry`, `okpoly-pack`.
5. [ ] Validação automática `just skill-check` (frontmatter, links, exemplos de comando existem).

## Critérios de completude (Definition of Done)

- [ ] Cada skill tem: quando usar, comandos copiáveis, DSL mínima, rubrica, regras duras, checklist.
- [ ] Exemplos de comando existem na CLI e rodam com `--help`.
- [ ] `just skill-check` verde.
- [ ] Cada skill referencia schema e exemplos em `examples/`.
