# Especificação Técnica — Ticket #43
## Preservar Pacotes Genéricos na Forja com purge_gambi false

### 1. Contexto e Motivação
Durante o ciclo de Continuous Deployment (CD), pacotes genéricos como `kn` e `cccp` são compilados pela esteira de CI e publicados no Generic Package Registry da Gambi (`gambi.2lp.in`).
Entretanto, o orquestrador `kn delivery` vinha adotando `purge_gambi = true` como padrão ao entregar binários para a Banca (Cloudflare R2).
Isso fazia com que, imediatamente após o upload, o `kn delivery` emitisse uma chamada `DELETE` na API de pacotes da Gambi, removendo os binários recém-publicados. Como consequência, imagens que dependiam do binário na Gambi (como a Dockerfile do `gossnab`) falhavam com HTTP 404.

### 2. Guardiã da Natasha (Árvore de Decisões)
- **Alternativa A (Descartada):** Fazer download de binários apenas do R2 da Banca no Dockerfile do Gossnab.
  - *Motivo do descarte:* A Gambi é o registro primário e interno da infraestrutura autônoma. Se o pacote for purgado da Gambi, quebra a coesão interna e ferramentas de ambiente isolado que dependem do registry local.
- **Alternativa B (Adotada):** 
  - Alterar o valor padrão de `purge_gambi` em `delivery.rs` para `false`. Pacotes da forja nunca devem ser destruídos silenciosamente a menos que o manifesto do projeto exija isso de forma explícita (`purge_gambi = true`).
  - Configurar explicitamente `purge_gambi = false` no manifesto `.gost/delivery.toml` do repositório `kombinat`.

### 3. Modificações Planejadas
1. `src/cd/delivery.rs`: alterar `purge_gambi: b.purge_gambi.unwrap_or(false)`.
2. `.gost/delivery.toml`: adicionar `purge_gambi = false` na seção `[binaries]`.
3. `tests/delivery_spec.rs`: adicionar asserção e teste garantindo que a ausência de `purge_gambi` no toml resulte em `false`, e que `purge_gambi = true` seja honrado quando configurado.
