# Especificação Técnica: Migração da Orquestração do Kombinat para a API do Gossnab e Expansão para CD (Ticket #5)

## 1. Contexto e Motivação
A gestão de fluxo de software do ecossistema centraliza-se no serviço vivo **`gossnab`** como Fonte Única da Verdade (SSOT).
Esta especificação descontinua a dependência de arquivos estáticos `kombinat.toml` em repositórios e expande o escopo do Kombinat para atuar como o agente canônico de Continuous Deployment (CD) e orquestração de dependências em cascata.

## 2. Requisitos Mandatórios

### 2.1 Integração com a API do Gossnab
- O Kombinat consulta a API viva do Gossnab (`GOSSNAB_URL`, padrão `https://gossnab.2lp.in/api/v1`) para resolver downstreams, grafo de dependências e alvos de compilação.
- Endpoints consumidos:
  - `GET /api/v1/packages/{pkg}/downstreams`: Retorna a lista de dependências e regras de propagação downstream.
  - `POST /api/v1/events/deployment`: Notifica o Gossnab sobre conclusão de deploy ou atualização em cascata.
- Mantém fallback funcional para carregamento via JSON/TOML local para execução offline ou testes.

### 2.2 Ciclo de Continuous Deployment (CD) Desacoplado
- **Consumo de Staging da Gambi:** A CI da Gambi apenas compila e empacota artefatos efêmeros no Generic Package Registry da forja (`PUT /api/packages/...`).
- **Despacho Externo:** O Kombinat obtém os artefatos efêmeros, valida checksums SHA-256 e os despacha para os storages de borda externos (Banca via Cloudflare R2 e Pratilera).
- **Purga Imediata de Staging:** Após o despacho com sucesso, o Kombinat executa `DELETE /api/packages/{owner}/generic/{package}/{version}/{filename}` na forja, garantindo quota zero de retenção residual na CI.
- **Atualização de Serviços via SSH:** Para serviços conteinerizados de infraestrutura (`compose.yaml`), o Kombinat conecta via SSH nos hosts (`obizero`, `obione`, `obitwo`) e dispara `docker compose pull && docker compose up -d`.
