# Spec #48 — Apontar `repo.address` da Pratilera para `https://pratilera.2lp.in`

- **Ticket:** `#48`
- **Escopo:** `src/cd/pratilera.rs`, `tests/pratilera_r2_spec.rs`

## Contexto e Árvore de Decisões
Com o domínio dedicado `https://pratilera.2lp.in` roteando via proxy para `twolp-bucket/pratilera/*`, o manifesto `index-v1.json` deve declarar `repo.address = "https://pratilera.2lp.in"`.
- **Escolha adotada:** atualizar `repo.address` em `build_pratilera_index_v1` para `"https://pratilera.2lp.in"`, mantendo o upload no R2 sob `pratilera/<app>.apk`.
- **Alternativa descartada:** manter `bucket.2lp.in/pratilera` exposto como endereço canônico da loja.
