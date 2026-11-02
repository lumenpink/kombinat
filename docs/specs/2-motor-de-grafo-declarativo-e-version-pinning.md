# Spec #2 — Motor de Grafo Declarativo e Version Pinning

## 1. Contexto e Objetivo
O `kombinat` precisa de um motor de grafo que determine exatamente quais repositórios downstream devem ser acionados quando um pacote upstream lança uma nova versão, respeitando diretivas de congelamento temporário (*version pinning*).

## 2. Requisitos Técnicos
1. **Modelo Declarativo (`kombinat.toml`)**:
   - `[service]`: configurações de rede, forja (`https://gambi.2lp.in`), token e diretório efêmero.
   - `[packages.<name>]`: catálogo de pacotes com URL canônica e tipo de artefato (`cargo`, `generic_staticlib`).
   - `downstreams`: lista de repositórios dependentes com arquivo alvo (`target_file`), estratégia de atualização (`cargo_dependency` ou `c_abi_static`), constante de versão (opcional para staticlibs) e flag de pinning (`pin`).
2. **Resolução de Grafo**:
   - Função `resolve_downstreams(&config, package_name, version) -> Vec<DownstreamAction>`:
     - Retorna as ações a executar para os dependentes registrados.
     - Se `pin` estiver definido no downstream: a ação é marcada como `Pinned(versao_pinada)` e não deve sofrer alteração automática.
3. **Serialização e Desserialização**:
   - Suporte completo a TOML e validação de consistência (URLs válidas, nomes não-vazios).

## 3. Plano de Ação (GOST DD-TDD)
- Fase 3: Especificação técnica (este documento).
- Fase 4: Teste vermelho em `tests/graph_spec.rs` cobrindo carregamento do TOML, resolução de downstreams e pinning.
- Fase 5: Implementação verde em `src/graph.rs` e integração em `src/lib.rs`.
- Fase 6: Refatoração e validação de idioms.
- Fase 7: Teste mutante validando a sensibilidade ao filtro de `pin`.
- Fase 8: Quality Gate (`cargo fmt`, `cargo clippy`, `cargo test`, `cccp check --strict`).
- Fase 9: Conclusão do ciclo DD-TDD e integração via `cccp merge`.

## 4. Conclusão e Laudo
Todas as etapas de validação e garantia de qualidade do ciclo Gosplan DD-TDD foram concluídas com êxito:
- Módulo `graph.rs` e manifesto `kombinat.toml` implementados cobrindo todo o ecossistema `joaju-*`.
- Suporte a version pinning e estratégias `cargo_dependency` e `c_abi_static` validado.
- Testes automatizados executados e 100% aprovados.
- Índice de conformidade `cccp check --strict`: 100%.

