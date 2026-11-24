# Especificação Técnica — Ticket #42

## 1. Problema Identificado
No comando `kn delivery`, quando ocorria uma falha durante a execução de uma frente de entrega, em determinados cenários a falha era apenas logada no stdout/stderr com `println!`, sem retornar `Err`. Especificamente:
1. Quando uma stack sofria rollback em `config.services` (`DeployOutcome::RolledBack { reason }`), ela imprimia uma mensagem de aviso e continuava, retornando `Ok(ExitCode::SUCCESS)`.
2. Quando um diretório local de site em `config.sites` não existia, ela imprimia aviso e retornava sucesso.
3. Além disso, o workflow de CI precisava enviar tanto `kn-linux-amd64` quanto `kn` para garantir compatibilidade com todos os clientes e containers.

Esse comportamento fazia com que orquestradores de entrega como o Gossnab assumissem falsos positivos (`status: "success"`), mascarando falhas críticas de infraestrutura e impedindo a convergência eventual de reprocessar artefatos não entregues.

## 2. Decisão Técnica (Árvore de Decisão para a Natasha)
- **Alternativa Descartada:** Ignorar o rollback no `kn` e deixar que healthchecks externos ou o Gossnab inspecionem logs textuais.
  - *Motivo do descarte:* Frágil, acoplado e propenso a falsos positivos. Todo comando CLI deve falhar de forma determinística (fail-fast com exit code não-zero) perante qualquer falha não recuperada de entrega.
- **Solução Adotada:** Retornar `Err(...)` imediatamente em caso de `DeployOutcome::RolledBack` e quando pastas de frentes de sites declaradas não forem encontradas. No workflow de CI, publicar tanto `kn-linux-amd64` quanto `kn` estáticos compilados via `x86_64-unknown-linux-musl`.

## 3. Escopo de Mudanças
- `src/cli.rs`:
  - Propagar erro em `DeployOutcome::RolledBack`.
  - Propagar erro quando diretório local de site não existir.
- `.forgejo/workflows/ci.yml`:
  - Publicar `kn-linux-amd64` e `kn` no generic packages da Gambi.

## 4. Validação e Critérios de Aceite
- [x] Testes unitários e de integração de entrega passando.
- [x] `cargo fmt --check` 100% aderente.
- [x] `cargo clippy --all-targets -- -D warnings` sem warnings.
- [x] `cccp check --strict` 100% (24/24).
