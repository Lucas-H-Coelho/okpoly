# Skills

Skills são o **manual de operação** que o agente de IA local carrega para usar o okpoly. Ficam em `skills/<nome>/SKILL.md` e seguem o formato de skills de agentes (Hermes/OpenCode): frontmatter com `name`/`description` + corpo em Markdown.

## Estrutura de uma skill

```
skills/
  okpoly-overview/
    SKILL.md
  ok-audio/
    SKILL.md
    references/exemplos.aok
  ok-mesh/
    SKILL.md
  ...
```

Cada `SKILL.md` deve conter:

1. **Quando usar** (gatilhos) e pré-requisitos.
2. **Comandos** com exemplos copiáveis (build/analyze/shot).
3. **DSL mínimo** e link para o schema em `schemas/`.
4. **Rubrica de qualidade** (números + o que olhar na imagem).
5. **Regras duras** (o que nunca fazer).
6. **Checklist de aceite** antes de dizer "pronto".

## Skills planejadas

| Skill | Uso |
|---|---|
| `okpoly-overview` | Visão geral, comandos comuns, fluxo de trabalho |
| `okshot` | Como servir e abrir prévias temporárias |
| `ok-audio` | Criar SFX/loops/música, analisar e criticar pelo espectrograma |
| `ok-mesh` | Modelar low-poly, olhar renders, checar `stats` |
| `ok-world` | Montar níveis e validar jogabilidade |
| `ok-anim` | Animações e checagem de loop/root motion |
| `ok-tex` | Paletas/materiais procedurais |
| `ok-registry` | Reusar assets existentes |
| `okpoly-pack` | Empacotar e validar o `.okpoly` |

## Regras duras (válidas para todas)

- **R1 — Schema primeiro:** não entregue asset sem passar em `validate`/`build`.
- **R2 — Sem código livre:** o agente escreve DSL, não código do engine.
- **R3 — Low-poly:** orçamento de triângulos, paleta limitada, sem texturas de terceiros.
- **R4 — Determinismo:** sempre informe `--seed` e use o mesmo ao regenerar.
- **R5 — Dois canais de revisão:** olhe a imagem (`shot`) e os números (`analyze --json`) antes de concluir.
- **R6 — TTL:** prévia temporária expira em 10 min; salve no projeto o que for aprovado.
- **R7 — Documentação viva:** mudou comando/DSL → atualiza a skill e o schema.
- **R8 — Formato padrão:** o entregável é sempre o formato aberto canônico (glTF/PNG/WAV+OGG); formatos extras só via `--export`.
