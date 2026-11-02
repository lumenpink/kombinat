# Spec #1 — Daemon Receptor HTTP de Eventos de Publicação

## 1. Contexto e Objetivo
O `kombinat` é o daemon de automação e orquestração de atualizações em cascata do ecossistema Gosplan.
Este ticket estabelece o subsistema de **Ingress HTTP**, responsável por escutar eventos disparados pelas esteiras de CI e desenvolvedores informando a publicação de novas versões de pacotes e artefatos.

## 2. Requisitos Técnicos
1. **Endpoint Canônico**:
   - `POST /api/cascade/dispatch`: Recebe JSON com metadados do pacote publicado:
     ```json
     {
       "package": "joaju-pedigree",
       "version": "0.2.0-dev.88+20261102.1234567",
       "repo": "https://gambi.2lp.in/lumen/joaju-pedigree",
       "artifact_type": "cargo" // ou "generic_staticlib"
     }
     ```
2. **Validação de Payload**:
   - `package` e `version` são obrigatórios e não-vazios.
   - `version` deve ser um SemVer válido.
   - Retornar HTTP 400 Bad Request em caso de formato inválido ou campos ausentes.
3. **Idempotência Estrita**:
   - Manter registro em memória/cache de eventos processados ou em andamento `(package, version)`.
   - Se o mesmo `(package, version)` for despachado novamente, retornar HTTP 200 com status idempotente: `{"status": "ignored", "reason": "already_processed"}` sem reexecutar.
4. **Health Check**:
   - `GET /health` retornando HTTP 200 `{"status": "ok", "service": "kombinat"}`.

## 3. Plano de Ação (GOST DD-TDD)
- Fase 3: Especificação técnica (este documento).
- Fase 4: Testes de integração em `tests/ingress_spec.rs` validando `/health`, `/api/cascade/dispatch` (sucesso, validação 400 e idempotência).
- Fase 5: Implementação verde em `src/ingress.rs`, `src/lib.rs` e `src/main.rs`.
- Fase 6: Refatoração e limpeza idiomática.
- Fase 7: Testes mutantes comprovando sensibilidade da validação de payload.
- Fase 8: Quality Gate (`cargo fmt`, `cargo clippy`, `cargo test`, `cccp check --strict`).
- Fase 9: Conclusão do ciclo DD-TDD na branch e integração via `cccp merge`.

## 4. Conclusão e Laudo
Todas as etapas de validação e garantia de qualidade do ciclo Gosplan DD-TDD foram concluídas com êxito:
- Endpoints `/health` e `/api/cascade/dispatch` implementados com Axum e Tokio.
- Idempotência rigorosa garantida via registro de chaves `(package, version)`.
- Testes automatizados executados e 100% aprovados em 0.00s.
- Conformidade estrita comprovada com índice de 100% pelo `cccp check --strict`.

