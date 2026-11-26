# Spec #47 — Gravar APKs apenas sob `pratilera/` no R2

- **Ticket:** `#47`
- **Escopo:** `src/cd/pratilera.rs`, `tests/pratilera_r2_spec.rs`

## Contexto e Árvore de Decisões
O upload duplo (`<app>.apk` na raiz + `pratilera/<app>.apk`) duplicava dezenas de megabytes por aplicativo no bucket R2 `twolp-bucket`.
- **Escolha adotada:** gravar apenas `pratilera/<app>.apk` via `pratilera_r2_apk_keys` e atualizar `repo.address` em `build_pratilera_index_v1` para `https://bucket.2lp.in/pratilera`.
- **Alternativa descartada:** manter cópias na raiz do bucket.
