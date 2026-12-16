# Especificação Técnica — Ticket #59
## Buscar artefatos compilados nas releases do GitHub e redistribuir pros destinos de casa

### 1. Contexto e Problema
No fluxo novo (GOST §10.8, formato tático no perfil Kollontai §5.5, ticket lumen/gost-profile-kollontai#35), quem compila é o GitHub Actions: o artefato nasce de commit com checks verdes e é anexado a uma release pública no GitHub — estável somente na tag `v*`; dev numa **única prerelease rolante** de tag `dev`. Release pública é download público sem autenticação. Falta o Kombinat consumir essa fonte: hoje ele só redistribui o que nasce dentro de casa (staging da Gambi). Este ticket é a camada de **artefato compilado** — distinta da camada de fonte do kombinat#58 (crates), sem misturar os fluxos. Fora do escopo: imagens de contêiner (GHCR direto) e pacotes de site (Gambi via Gossnab).

### 2. Árvore de Decisões (Registro para a Natasha)
- **Decisão: módulo novo `src/cd/github_artifacts.rs` + comando `kn redistribute --repo <dono>/<nome> --channel <dev|stable> [--version <v>]`**, com a busca na API pública de releases do GitHub (sem auth, como manda o formato).
  - *Alternativa descartada:* uma frente nova dentro do `kn delivery`.
  - *Motivo:* o `delivery` opera sobre o staging da Gambi de um repo local; a fonte GitHub é externa, por repo e canal, com idempotência própria — comando próprio, reusando os mesmos destinos (Banca/Pratilera) pelas funções existentes.
- **Decisão: seleção de release pelo formato canônico** — estável: release da tag `v<versão>` (ou a tag pura), nunca prerelease; dev: a prerelease rolante de tag `dev`. Versão do canal dev é extraída do nome do artefato (nomeação canônica `<app>-<versão>-<alvo>.<ext>` do §5.3/§5.5); no estável, a versão é a da tag, autoritativa.
- **Decisão: destinos derivados do `delivery.toml`** — artefato `.apk` vai pra Pratilera (`publish_apk`, que regenera o `packages.json`) quando há seção `[mobile]`; artefato cujo nome contém uma plataforma declarada em `[binaries].platforms` vai pra Banca (`publish_binary_to_banca`, canal `stable`/`nightly`); o resto é ignorado com registro no relatório. Nada de destino hardcoded por app.
- **Decisão: idempotência por (app, versão, SHA-256 do artefato) num livro-razão JSON do Kombinat** (`DeliveredLedger`, caminho configurável; padrão `<dir>/.kombinat-delivered.json`). O executor baixa o artefato, calcula o SHA-256, consulta o livro e só entrega o que ainda não consta; ao entregar, registra. Reprocessar a mesma release não duplica entrega em nenhum destino.
  - *Alternativa descartada:* confiar só na idempotência interna de cada destino (a Banca faz upsert por app/versão e a Pratilera substitui a mesma versão).
  - *Motivo:* o critério do ticket é por versão **+ SHA do artefato**: mesma versão com bytes diferentes (rebuild) é artefato novo e deve ser entregue; e a consulta prévia evita reenviar o que já está entregue, que é o comportamento observável do aceite.
- **Decisão: busca e download atrás de funções injetáveis** (`fetcher` de bytes por URL; `BancaStore` é a porta existente) — produção usa `ureq` sem auth; testes usam dublês com fixtures da API.

### 3. Desenho
- `GithubRelease { tag_name, prerelease, assets }` / `GithubAsset { name, download_url, size }`; `parse_releases_json` (pura) sobre a resposta de `GET /repos/{owner}/{repo}/releases`; `fetch_releases(owner, repo)` via `ureq` com User-Agent, sem credencial.
- `select_release(releases, channel, version) -> Result<&GithubRelease, String>` pelas regras do formato.
- `asset_version(app, filename) -> Option<String>` pela nomeação canônica.
- `plan_redistribution(config, release, channel, version) -> Vec<PlannedAsset>` classificando cada asset (Pratilera/Banca+plataforma/ignorado).
- `redistribute(...) -> RedistributeReport { release_tag, delivered, skipped_already_delivered }` executando o plano com fetcher e destinos injetados e mantendo o livro-razão.
- CLI: `Commands::Redistribute` carrega o `DeliveryConfig` do `--dir` (mesma carga do `kn delivery`), busca, seleciona, executa com `R2BancaStore`/`PratileraConfig` reais e salva o livro.

### 4. Critérios de Aceite
- [ ] Artefato de release estável do GitHub chega à Banca pela busca do Kombinat.
- [ ] Artefato da prerelease dev (rolante) chega à Banca pelo mesmo caminho.
- [ ] O índice da Pratilera é regenerado a partir de um APK vindo de release do GitHub.
- [ ] Reprocessar o mesmo artefato (mesma versão + mesmo SHA) não duplica a entrega em nenhum destino.
- [ ] Testes aprovados (`github_artifacts_spec`) e suíte do repo verde.
