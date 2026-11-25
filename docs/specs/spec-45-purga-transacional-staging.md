# Especificação Técnica — Ticket #45
## Purga Transacional de `site.tar.gz` Apenas Após Todas as Frentes do Delivery

### 1. Contexto e Problema
Em `src/cd/staging.rs`, `dispatch_staged_site` apagava `site.tar.gz` da Gambi imediatamente após publicar no Cloudflare Pages. Quando uma frente posterior (como `[services]`) falhava, as retentativas do `gossnab` falhavam com HTTP 404 ao tentar baixar `site.tar.gz` novamente.

### 2. Árvore de Decisões (Registro para a Natasha)
- **Decisão: Desacoplar a purga de `dispatch_staged_site` e executá-la ao final de `Commands::Delivery` em `src/cli.rs`**
  - `dispatch_staged_site` continua baixando, desempacotando e publicando no Cloudflare Pages, mas **retorna** o plano de purga ou apenas deixa a purga explícita via `purge_staged_site` / executado ao final de `Commands::Delivery` somente quando todas as frentes (`binaries`, `mobile`, `sites`, `services`) concluírem com `Ok`.
  - *Alternativa descartada:* Desligar a purga por completo.
  - *Motivo:* Sem purga, os tarballs efêmeros de staging acumulariam na Gambi. Purgar apenas após o sucesso global preserva tanto a limpeza da Gambi quanto a idempotência em retries.

### 3. Critérios de Aceite
- [x] `dispatch_staged_site_without_purge` (ou `dispatch_staged_site` sem purga imediata) não deleta `site.tar.gz` durante o passo `[sites]`.
- [x] `Commands::Delivery` em `src/cli.rs` purga `site.tar.gz` ao final somente após todas as frentes concluírem com sucesso.
- [x] Testes aprovados (`staging_spec`, `cccp check --strict`).
