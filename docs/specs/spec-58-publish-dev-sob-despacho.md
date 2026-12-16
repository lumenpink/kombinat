# Especificação Técnica — Ticket #58
## Publish da dev sob despacho do Gossnab, só o SHA aprovado

### 1. Contexto e Problema
No desenho de publicação dupla (lumen/gost#63), o executor do publish da dev é o Kombinat, disparado pelo Gossnab (lumen/gossnab#94): checks verdes no GitHub → webhook → Gossnab valida repo/SHA e despacha → Kombinat publica a dev no registro Cargo da Gambi a partir do mesmo commit aprovado. O contrato entre as pontas foi fechado antes das implementações (comentário "Contrato gossnab#94 ↔ kombinat#58" nos dois tickets). Falta o lado do Kombinat: hoje `kn publish` só conhece `apk`, `banca`, `artifact` e `site` — não há caminho de publish de crate, nem guarda de despacho, nem checkout por SHA.

### 2. Árvore de Decisões (Registro para a Natasha)
- **Decisão: subcomando novo `kn publish crate --repo <dono/nome> --sha <sha40>`**, exatamente os argumentos que o despacho do gossnab#94 emite (`enqueue_and_spawn_kn` roda `kn publish crate --repo ... --sha ...`).
  - *Alternativa descartada:* reusar `publish banca` ou `publish artifact` com flags extras.
  - *Motivo:* banca/artifact publicam arquivos no R2; crate publica código-fonte versionado num registro Cargo, a partir de um commit — semântica e destino diferentes, subcomando próprio.
- **Decisão: guarda de despacho consultando a API do Gossnab antes de qualquer clone/publish.** O fluxo busca `GET <gossnab>/api/v1/dispatches?app=<repo>&kind=publish-dev&limit=50` e só prossegue se existir dispatch com `app`, `kind = publish-dev` e `version = SHA` exatos e status `pending` ou `running` (o despacho vivo que disparou esta execução). Sem despacho correspondente — ou com o Gossnab inalcançável — o publish é recusado: fail-closed, porque "sem despacho, sem publish" é critério de aceite, não convenção.
  - *Alternativa descartada:* confiar que só o Gossnab invoca o comando.
  - *Motivo:* invocação manual acidental ou agendada publicaria dev sem checks verdes; a consulta é barata e o cliente do Gossnab já existe neste repo (`resolve_gossnab_url`).
- **Decisão: checkout exato por clone completo + `git checkout <sha>` + conferência `git rev-parse HEAD == <sha>`**, reusando o padrão de URL autenticada da cascata (`build_auth_clone_url`, token das envs `GAMBI_2LP_IN_TOKEN`/`GAMBI_TOKEN`/`FORGEJO_TOKEN`).
  - *Alternativa descartada:* clone raso (`--depth 1`) da branch padrão e checkout posterior.
  - *Motivo:* o SHA despachado pode não ser a ponta da branch (merge commit recém-espelhado, corrida com push novo); clone raso nem sempre contém o objeto. Os repos da fábrica são pequenos; clone completo é simples e correto.
- **Decisão: `cargo publish --no-verify --registry gambi` executado por um executor injetável** (`publish_runner`), cuja implementação de produção é o processo `cargo` na raiz do checkout. Sem `--no-verify` o cargo tentaria compilar/verificar — o contrato proíbe reteste: os checks verdes do GitHub aprovaram aquele SHA.
- **Decisão: o relatório do publish lê nome e versão do `Cargo.toml` do checkout** (o que foi publicado, de fato) e o módulo é `src/cd/crate_publish.rs`, ao lado dos demais destinos de CD.

### 3. Desenho
- `parse_repo_full_name("dono/nome") -> (dono, nome)` com validação; `validate_sha` exige hex de 40.
- `DispatchView { app, version, kind, status }` + `dispatch_authorizes(&[DispatchView], repo, sha) -> bool` (puro): casa exata de app/kind/version e status `pending`/`running`.
- `fetch_publish_dispatches(gossnab_url, repo) -> Result<Vec<DispatchView>, String>` via `ureq`.
- `checkout_exact_sha(clone_url, sha, dest) -> Result<PathBuf, String>`: clone, checkout, rev-parse — divergência ou SHA inexistente é erro sem publish.
- `publish_dev_crate(req, dispatches, publish_runner) -> Result<CratePublishReport, String>`: valida → guarda de despacho (`ERR_CRATE_PUBLISH_NO_DISPATCH`) → checkout → exige `Cargo.toml` na raiz → runner → relatório com pacote/versão do manifesto.
- CLI: `PublishCommands::Crate(PublishCrateArgs)` com `--repo`, `--sha`, `--forge` (env `GAMBI_URL`, padrão `https://gambi.2lp.in`) e `--gossnab-url` (opcional; padrão `resolve_gossnab_url`).

### 4. Critérios de Aceite
- [ ] Despacho com SHA X publica exatamente o commit X no registro da Gambi (nos testes: o executor falso observa `HEAD == X` e o manifesto de X no diretório do publish).
- [ ] SHA inexistente ou divergente falha sem publicar nada (executor nunca é invocado).
- [ ] Nenhum publish acontece sem despacho do Gossnab correspondente (guarda cobre status encerrado, SHA diverso, kind diverso e Gossnab inalcançável).
- [ ] Testes aprovados (`crate_publish_spec`) e suíte do repo verde.
