# Spec #4 — Registrar Urupema e Cascata Downstream para Lauda

- **ID do Ticket:** #4
- **Status:** Concluído (Fase 9: Finish & Close)
- **Autora:** Lumen
- **Alinhamento:** GOST 2.0.0

## 1. Contexto e Objetivo
O `urupema` é o módulo de sanitização e segmentação MIME utilizado pelo `lauda` (nos sub-crates `lauda-server` e `lauda-index`).
Para manter o ecossistema sincronizado de forma contínua a cada nova publicação do `urupema` no registro Gambi, o `kombinat` deve reconhecer o pacote `urupema` em seu grafo declarativo (`kombinat.toml`) e mapear os dois arquivos manifestos do `lauda` como alvos downstream:
1. `lauda-server/Cargo.toml`
2. `lauda-index/Cargo.toml`

## 2. Requisitos Técnicos
1. **Configuração Declarativa em `kombinat.toml`:**
   Adicionar a entrada do pacote `urupema`:
   ```toml
   [packages."urupema"]
   canonical_repo = "https://gambi.2lp.in/lumen/urupema"
   type = "cargo"
   downstreams = [
     { repo = "https://gambi.2lp.in/lumen/lauda", target_file = "lauda-server/Cargo.toml", update_type = "cargo_dependency" },
     { repo = "https://gambi.2lp.in/lumen/lauda", target_file = "lauda-index/Cargo.toml", update_type = "cargo_dependency" }
   ]
   ```
2. **Resolução de Grafo:**
   - Validar que `config.resolve_downstreams("urupema", version)` retorne 2 ações de atualização do tipo `cargo_dependency`.
   - Ambas as ações devem apontar para o repositório `https://gambi.2lp.in/lumen/lauda`.
3. **Persistência e Recarga do Serviço:**
   - Validar a integridade sintática e semântica de `kombinat.toml`.
   - Reiniciar o daemon `kombinat.service` via `systemctl --user restart kombinat` após a conclusão.

## 3. Critérios de Aceitação
- Testes automatizados em `tests/graph_spec.rs` verificando o carregamento e resolução do pacote `urupema` a partir do `kombinat.toml` real do repositório.
- Zero warnings em `cargo clippy --all-targets -- -D warnings` e formatação limpa em `cargo fmt -- --check`.
- Índice de conformidade `cccp check --strict` em 100%.

## 4. Checklist GOST DD-TDD
- [x] **Fase 1: Ticket** — Ticket #4 aberto e rastreado no Forgejo.
- [x] **Fase 2: Branch** — Branch `feat/4-registrar-urupema-e-cascata-downstream-para-lauda` criada.
- [x] **Fase 3: Spec** — Especificação técnica redigida.
- [x] **Fase 4: Red Test** — Teste comprovando ausência da resolução de `urupema` no `kombinat.toml`.
- [x] **Fase 5: Green Implement** — `kombinat.toml` atualizado com o pacote `urupema` e seus downstreams.
- [x] **Fase 6: Refactor** — Limpeza e ordenação consistente do manifesto.
- [x] **Fase 7: Mutation Test** — Cobertura de mutantes no grafo de dependências do `urupema`.
- [x] **Fase 8: Quality Gate** — Validação rigorosa com fmt, clippy, testes e `cccp check --strict`.
- [x] **Fase 9: Finish & Close** — Atualização do changelog e fechamento do ciclo.
