# tests/

Testes de integração do monorepo e `fixtures/` pequenas e legais (amostras de assets, headers, respostas esperadas).

Por crate, os testes unitários ficam em `crates/<nome>/tests/` ou módulos `#[cfg(test)]`. Aqui ficam os testes cruzados: build → analyze → shot → pack.
