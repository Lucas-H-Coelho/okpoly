# Workflow com IA

## O loop central

```
descrição do asset/jogo
      │
      ▼
[IA] escreve o DSL (.aok / .mesh.json / …)
      │
      ▼
okpoly <tool> build  ──► asset final + manifest
      │
      ├── okpoly <tool> analyze --json  ──► métricas objetivas
      └── okpoly <tool> shot --ttl 600  ──► imagens temporárias (URLs)
      │
      ▼
[IA] compara imagens + números com a rubrica da skill
      │
      ├── ok?  ──► salva no projeto / mostra no studio
      └── não ──► edita o DSL e repete (limite de iterações)
```

## Papéis

- **Agente de IA local (redator + crítico):** lê as skills, escreve o texto do DSL, lê o JSON/imagens de retorno e decide o próximo ajuste.
- **CLI (ferramentas):** valida, compila, mede e fotografa. Nunca "adivinha": erro é erro, com código e mensagem acionável.
- **Humano:** define a ideia, acompanha pelo `studio`, ajusta na UI, aprova/salva o que for bom.

## Onde o projeto fica

Os projetos ficam em `data/<ferramenta>/<projeto>/<asset>/` (diretório local, ignorado pelo Git), por exemplo:

```
data/ok-audio/primeiro_projeto/explosion_1/
  explosion.aok      # fonte escrito pelo agente
  explosion.wav      # saída
  explosion.ogg
  manifest.json
```

Os comandos abaixo usam esse caminho; o build grava o resultado ao lado do DSL.
Prévias temporárias (`shot`/`analyze`) ficam em `~/.cache/okpoly/previews/`.

## Regras da casa

1. **O DSL é a fonte da verdade.** UI e IA editam o mesmo arquivo de texto.
2. **Feedback sempre em dois canais:** números (`--json`) + imagem (preview). Uma IA de visão lê imagens; um modelo só-texto usa os números.
3. **Prévias têm prazo de validade:** 10 min por padrão (`--ttl`). O que presta vira asset do projeto; o resto é descartado.
4. **Sem oráculo:** a rubrica de aceite fica na skill (ex.: "clipping < 1%, silhueta legível em 4 vistas, ≤ 1500 tris, sem partes soltas") e pode ser checada por `analyze`/`stats` + olhar.
5. **Orçamentos limitam o loop:** máximo de N iterações por comando/tarefa; cada comando imprime resumo curto (não despeja arquivos).
6. **Determinismo:** sempre um `--seed` no manifest; regenerar com a mesma seed dá o mesmo hash.
7. **Nada de mágica escondida:** cada ferramenta tem um schema JSON publicado em `schemas/` e exemplos em `examples/`.

## Exemplo — criar um efeito sonoro de moeda

```
1. IA lê a skill ok-audio (rubrica de SFX: ataque < 20 ms, duração 0,2–0,5 s, sem clipping, brilho alto).
2. Escreve examples/audio/coin.aok: dois tons ascendentes (B5 → E6), envelope rápido, ruído leve.
3. okpoly audio build examples/audio/coin.aok --out coin.ogg --seed 7 --json
4. okpoly audio shot coin.ogg --ttl 600 --json  → wave.png, spec.png, url, expires_at
5. IA olha: o espectrograma mostra... o ataque está lento, sem clipping? Ajusta o ADSR no .aok e repete.
6. okpoly audio analyze coin.ogg --json → confere rubrica; salva no projeto.
```

## Exemplo — modelar uma lâmpada low-poly

```
1. IA lê ok-mesh (rubrica: ≤ 1500 tris, simetria radial, base robusta, −0,2, silhueta legível).
2. Escreve lamp.mesh.json: base = cilindro, haste = caixa fina, cúpula = cone truncado, cor paleta 2.
3. okpoly mesh build lamp.mesh.json --out lamp.glb --json
4. okpoly mesh shot lamp.glb --views front,side,top,iso --ttl 600 --json
5. okpoly mesh stats lamp.glb --json
6. IA olha as 4 imagens: a cúpula parece pesada... ajusta a proporção e o número de segmentos; repete.
```

## Como avaliar se a ferramenta funciona

- A IA consegue gerar um asset aceitável em **poucas iterações** (idealmente ≤ 2–3) usando só CLI + imagens + rubrica.
- O humano consegue abrir o `studio`, ver o asset, mexer e salvar sem tocar em código.
- O mesmo DSL + seed reproduz o mesmo hash.
- Testes automatizados (schema, golden, propriedades) passam em CI.

## Limites/anti-padrões

- Não devolver base64 gigante no stdout; o agente deve receber **paths/URLs** e um resumo.
- Não criar ferramenta só-UI (a IA precisa da CLI) nem só-CLI (o humano precisa ver).
- Não usar assets externos/proprietários; low-poly é procedural por padrão.
- Não deixar o agente escrever código arbitrário da engine: ele escreve **DSL** e usa as ferramentas.
