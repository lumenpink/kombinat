# Spec #3 — Executor Autônomo DD-TDD com Isolamento Efêmero

## 1. Contexto e Objetivo
O `kombinat` executa de ponta a ponta as atualizações de dependências no ecossistema sem intervenção humana, garantindo:
1. **Preservação do Trabalho Local**: Se o repositório local estiver sujo (*dirty*), em outra branch ou com conflito no `pull`, o Kombinat nunca altera arquivos locais; em vez disso, opera em um clone efêmero isolado em `/tmp/kombinat/<repo>-<timestamp>`.
2. **Execução Estrita do Ciclo DD-TDD**: Criação de branch via `cccp`, aplicação da versão no arquivo alvo, compilação acelerada com `sccache` e portões de qualidade (`cargo test`, `cargo clippy`, `cccp check --strict`).
3. **Decisão Autônoma**:
   - 100% aprovado: encerra ticket com laudo da Fase 9, faz merge e push.
   - Falha: mantém a branch isolada para auditoria e posta o log de erro no Forgejo sem quebrar a `main`.

## 2. Requisitos Técnicos
1. **Módulo de Auditoria de Workspace (`audit_workspace`)**:
   - Detecta se o diretório local está limpo (`git status --porcelain` vazio), na branch `main` e sem divergências.
   - Classifica o modo de execução como `Local` ou `EphemeralClone(motivo)`.
2. **Módulo de Edição de Manifestos (`apply_update`)**:
   - Suporta substituição de versão em `Cargo.toml` (`[dependencies] <pkg> = { version = "<version>" }`).
   - Suporta substituição de constantes em `build.rs` (`const <CONSTANT>: &str = "<version>";` ou variáveis correspondentes).
3. **Módulo de Execução e Limpeza (`WorkerEngine`)**:
   - Executa validações em ambiente controlado com `RUSTC_WRAPPER=sccache`.
   - Garante a limpeza estrita de diretórios efêmeros criados em `/tmp/`.

## 3. Plano de Ação (GOST DD-TDD)
- Fase 3: Especificação técnica (este documento).
- Fase 4: Teste vermelho em `tests/worker_spec.rs` validando decisão de isolamento e atualização de manifestos.
- Fase 5: Implementação verde em `src/worker.rs` e integração no `src/lib.rs`.
- Fase 6: Refatoração e limpeza.
- Fase 7: Testes mutantes para sensibilidade de auditoria de workspace.
- Fase 8: Quality Gate (`cargo fmt`, `cargo clippy`, `cargo test`, `cccp check --strict`).
- Fase 9: Conclusão do ciclo DD-TDD e integração via `cccp merge`.

## 4. Conclusão e Laudo
Todas as etapas de validação e garantia de qualidade do ciclo Gosplan DD-TDD foram concluídas com êxito:
- Motor de auditoria de workspace implementado com isolamento estrito para clones efêmeros em caso de diretório dirty ou fora da main.
- Módulos de substituição precisa de versões para `Cargo.toml` e `build.rs` validados.
- Testes automatizados executados e 100% aprovados.
- Índice de conformidade Gosplan `cccp check --strict`: 100%.

