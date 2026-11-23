# Spec #40: Atualizar Perfil Lilya para Versão 2.2.0

## 1. Contexto e Motivação
Com o lançamento do GOST Lilya 2.2.0 e Kollontai 2.2.0, o compilador Rust de referência foi atualizado para rustc >= 1.100.0 e as rotas canônicas de regras foram unificadas. O repositório kombinat precisa atualizar suas definições de governança (.gost/GOST.md e .gost/rules.toml) para herdar as regras e padrões da versão 2.2.0.

## 2. Escopo
- Atualizar referências de `2.1.0` para `2.2.0` em `.gost/GOST.md` e `.gost/rules.toml`.
- Atualizar requisito de compilador Rust para `rustc >= 1.100.0` em `.gost/GOST.md`.
- Validar conformidade estrita com `cccp check --strict`.
- Validar suíte de testes do repositório (`cargo test`).

## 3. Plano de Implementação (GOST DD-TDD)
1. Fase 3: Especificação técnica (este documento).
2. Fase 4: Teste Red (N/A - atualização de governança).
3. Fase 5: Atualização de `.gost/GOST.md` e `.gost/rules.toml`.
4. Fase 6-7: Refatoração e Mutação (N/A).
5. Fase 8: Quality Gate (`cargo test` e `cccp check --strict`).
6. Fase 9: Fechamento do ticket e integração.

## 4. Árvore de Decisão e Guardiã da Natasha
- **Por que atualizar para Lilya 2.2.0?** O kombinat é a esteira e executor de entregas do ecossistema, devendo ser o pioneiro em manter governança alinhada às normas canônicas para garantir a integridade dos artefatos publicados.
- **Alternativa descartada:** Permanecer em 2.1.0 geraria incompatibilidades de auditoria nos gates de CI e descontinuidade com os nós satélites.

## 5. Resultados e Validação
- cccp check: 24/24 PASS (100% de conformidade com Lilya 2.2.0).
- cargo test: Todas as suítes de testes (artifacts, banca, cascade, cd_dispatch, cd_docs, cd_retention_and_rollback, cli_pure_executor, cli, delivery, gossnab_client, hermetic, pages, pratilera_r2, r2_and_pages, schema_cascade, ssh_deploy, staging) passaram com 100% de sucesso.
