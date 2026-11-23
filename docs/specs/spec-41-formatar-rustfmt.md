# Spec #41: Formatar Linha Longa no CLI para Conformidade com Rustfmt

## 1. Contexto e Motivação
A esteira de CI do Kombinat falhou no Quality Gate (`cargo fmt --check`) devido a uma linha excedendo o limite de caracteres na instrução `.map_err` de `src/cli.rs:558`. Com a atualização para o toolchain Rust 1.100.0, o formatador exige a quebra canônica em múltiplas linhas.

## 2. Escopo
- Formatar `src/cli.rs` via `cargo fmt`.
- Garantir que `cargo fmt --check` execute com código de retorno 0.
- Validar conformidade normativa estrita com `cccp check --strict`.

## 3. Plano de Implementação (GOST DD-TDD)
1. Fase 3: Especificação técnica (este documento).
2. Fase 4: Red Test (`cargo fmt --check` já acusa a falha).
3. Fase 5: Execução do `cargo fmt` em `src/cli.rs`.
4. Fase 6-7: Refatoração / Mutação (N/A).
5. Fase 8: Quality Gate (`cargo fmt --check` e `cccp check --strict`).
6. Fase 9: Fechamento do ticket e sincronização.

## 4. Árvore de Decisão e Guardiã da Natasha
- **Por que corrigir a formatação?** O gate de CI do Kombinat aplica `--strict` em formatação (`cargo fmt --check`). Manter a formatação padronizada previne rejeições de build no Forgejo runner.

## 5. Resultados e Validação
- cargo fmt: Passou com 100% de conformidade (`cargo fmt --check`).
- cccp check: 24/24 PASS (100% de conformidade com Lilya 2.2.0).
