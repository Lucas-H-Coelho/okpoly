# Playbook — como o Glimmer constrói o okpoly

Este é o contrato de trabalho entre o **Glimmer** (agente de IA local) e o **humano** no monorepo. O agente constrói; as ferramentas (testes, validadores) e o humano (revisão) julgam.

## Os três papéis

| Papel | Faz | Não faz |
|---|---|---|
| **Humano** | Prioriza, aprova desenho/arquitetura, revisa PRs, fecha cartões de "Revisão" | Não edita código-fonte do núcleo no dia a dia |
| **Glimmer** | Puxa cartão, implementa, testa, documenta, move o cartão, commita | Não muda escopo/roadmap sem um cartão próprio; não toca em outra pasta |
| **Ferramentas** | `cargo fmt/clippy/test`, validadores (gltf-validator, ffprobe), skills | — |

## O kanban (arquivos Markdown, versionados)

Cada pasta de ferramenta tem um **`KANBAN.md`** próprio; existe também um `KANBAN.md` global de épicos na raiz.

Colunas (sempre nesta ordem):

1. **Backlog** — tudo que foi pensado; ainda não puxável.
2. **Pronto para fazer** — primeiro(s) cartão(ões) com pré-requisitos cumpridos; o Glimmer pega **o primeiro**.
3. **Em andamento** — **limite WIP = 1** (um cartão por vez).
4. **Revisão** — pronto nos gates, esperando olho humano (use para mudanças de arquitetura/DSL/design; cartões triviais podem ir direto para Feito).
5. **Feito** — gates verdes + critérios de aceite + docs/skill atualizados.

Formato do cartão:

```markdown
- [ ] **AUD-2** — motor DSP determinístico (48 kHz) → aceite: WAV 16-bit válido, seed fixa gera mesmo hash
```

Movimente o cartão **editando o arquivo** (cortando a linha de uma seção para outra). Nunca invente cartões novos no cartão de outro ID; tarefa nova entra no Backlog com o próximo ID livre.

## Loop de trabalho do Glimmer (um cartão = uma sessão curta)

1. **Ler contexto mínimo**: `README.md` da crate, `ROADMAP.md`, o cartão e a skill relacionada. Não ler arquivos fora do escopo.
2. **Confirmar o aceite** do cartão (critérios objetivos). Se estiver ambíguo, anote a dúvida em `## Bloqueios` do `KANBAN.md` e pare.
3. **Mover o cartão** para `Em andamento`.
4. **Implementar** com teste primeiro quando fizer sentido; mudanças pequenas e focadas.
5. **Rodar os gates** (obrigatórios):
   ```sh
   cargo fmt --check
   cargo clippy --release -- -D warnings
   cargo test --release
   ```
   Mais os gates específicos do cartão (ex.: `gltf-validator`, `ffprobe`, `just skill-check`).
6. **Atualizar docs/skill/exemplo** quando a interface/DSL mudar.
7. **Mover o cartão** para `Feito` (ou `Revisão` se o cartão disser `revisão: humano`).
8. **Commit** atômico: `feat(ok-audio): AUD-2 motor DSP determinístico` (ou `fix`, `docs`, `test`, `refactor`).

### Regras de escopo (duras)

- **R1 — Um cartão por vez** (WIP 1). Não comece outro antes de mover o atual.
- **R2 — Só o dono do cartão:** altere apenas arquivos das crates mencionadas no cartão + docs/skills correspondentes.
- **R3 — Sem dependência nova sem cartão:** se precisar de crate externa, crie/use um cartão de dependência no Backlog e pare.
- **R4 — Determinismo:** toda geração tem `--seed` e teste de reprodutibilidade.
- **R5 — Formatos padrão:** saída de asset é glTF/PNG/WAV/OGG (ver `docs/formats.md`); formatos extras só via `--export`.
- **R6 — Feedback curto:** comandos e testes não despejam arquivos gigantes; o agente devolve resumo + JSON.
- **R7 — `data/` é local:** nunca commite conteúdo de `data/` (já ignorado); projetos do agente ficam lá.
- **R8 — Sem asset proprietário.**

## Ordem de execução (fila inicial)

O `KANBAN.md` global tem os épicos; a ordem prática inicial é:

1. `crates/ok-core` — fundação do workspace.
2. `crates/ok-preview` — `okshot` (prévias + servidor).
3. `crates/ok-audio` — `okaudio`.
4. `crates/ok-mesh` — `okmesh`.
5. `crates/ok-cli` — binário `okpoly` agregando o que existir.
6. `crates/ok-world`, `crates/ok-anim`, `crates/ok-tex`, `crates/ok-registry`.
7. `studio/` e `skills/` em paralelo ao final de cada ferramenta.

## Prompts de execução (para o humano colar no Hermes)

**Puxar o próximo cartão:**
```
Você está no repositório okpoly. Leia docs/build-playbook.md, escolha o primeiro cartão em "Pronto para fazer" do KANBAN.md global (ou do KANBAN.md da crate indicada) e execute o loop de trabalho até o "Feito". Não pegue mais de um cartão.
```

**Fechar um cartão específico:**
```
No okpoly, execute o cartão <ID> seguindo docs/build-playbook.md. Rode os gates, atualize docs/skill se mudar interface, mova o cartão e faça o commit.
```

## Estado e comunicação

- O estado do trabalho vive nos `KANBAN.md` + git; sem serviço externo.
- Bloqueio: `## Bloqueios` no board da crate com pergunta objetiva e cartão ID.
- Decisão de arquitetura/DSL: registrar ADR em `docs/adr/NNNN-*.md` (o cartão vira `Revisão`).
- O hábito é: **cartão pequeno, teste verde, commit claro, board atualizado.**
