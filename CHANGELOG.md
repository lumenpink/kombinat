# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.3] - 2026-12-25

### Features
- **cd:** fmt: rustfmt no código do #69 (ref #69 - ph5)
- **cd:** remoção de entrada órfã do índice da Pratilera (kn publish remove-pratilera) (ref #69 - ph5)

### Bug Fixes
- **cd:** receita da Banca roda com PYTHONPATH do checkout (ref #105 - ph5)
- **cd:** fmt: rustfmt no código do #97 (ref #97 - ph5)
- **cd:** fmt: rustfmt no código do #98 (ref #98 - ph5)
- **cd:** pré-voo da curadoria nomeia o pré-requisito que falta (ref #97 - ph5)
- **cd:** resolução do APK só pela listagem real do pacote (ERR_PACKAGE_NO_APK) (ref #98 - ph5)

### Testing
- **cd:** spec do ambiente da receita da Banca (PYTHONPATH do checkout) (ref #105 - ph4)
- **cd:** contrato da remoção de entrada do índice da Pratilera (ref #69 - ph4)
- **cd:** contrato do pré-voo da curadoria: pré-requisito nomeado (ref #97 - ph4)
- **cd:** contrato da resolução do APK no pacote: só a listagem real (ref #98 - ph4)

### Maintenance
- **cd:** receita da Banca roda com PYTHONPATH do checkout (closes #105)' (#106) from fix/105-curadoria-pythonpath into main
- **release:** selo da release limpa 0.1.2 (tag v0.1.2 ancorada)' (#104) from release/0.1.2 into main
- **release:** v0.1.2 - Kombinat 0.1.2
- **cd:** remoção de entrada órfã do índice da Pratilera (closes #69)' (#103) from feat/69-remover-entrada-indice into main
- **cd:** pré-voo da curadoria nomeia o pré-requisito que falta (closes #97)' (#102) from fix/97-preflight-curadoria into main
- **cd:** resolução do APK só pela listagem real do pacote (closes #98)' (#101) from fix/98-resolucao-apk-pacote into main
- **release:** selo da release limpa 0.1.1 (tag v0.1.1 ancorada)' (#95) from release/0.1.1 into main

## [0.1.2] - 2026-12-25

### Features
- **cd:** fmt: rustfmt no código do #69 (ref #69 - ph5)
- **cd:** remoção de entrada órfã do índice da Pratilera (kn publish remove-pratilera) (ref #69 - ph5)

### Bug Fixes
- **cd:** fmt: rustfmt no código do #97 (ref #97 - ph5)
- **cd:** fmt: rustfmt no código do #98 (ref #98 - ph5)
- **cd:** pré-voo da curadoria nomeia o pré-requisito que falta (ref #97 - ph5)
- **cd:** resolução do APK só pela listagem real do pacote (ERR_PACKAGE_NO_APK) (ref #98 - ph5)

### Testing
- **cd:** contrato da remoção de entrada do índice da Pratilera (ref #69 - ph4)
- **cd:** contrato do pré-voo da curadoria: pré-requisito nomeado (ref #97 - ph4)
- **cd:** contrato da resolução do APK no pacote: só a listagem real (ref #98 - ph4)

### Maintenance
- **cd:** remoção de entrada órfã do índice da Pratilera (closes #69)' (#103) from feat/69-remover-entrada-indice into main
- **cd:** pré-voo da curadoria nomeia o pré-requisito que falta (closes #97)' (#102) from fix/97-preflight-curadoria into main
- **cd:** resolução do APK só pela listagem real do pacote (closes #98)' (#101) from fix/98-resolucao-apk-pacote into main
- **release:** selo da release limpa 0.1.1 (tag v0.1.1 ancorada)' (#95) from release/0.1.1 into main

## [0.1.1] - 2026-12-24

### Bug Fixes
- resolver dono por host e sanitizar URL de clone (closes #93 - ph9)
- **publish:** resolver dono por host e sanitizar erro (ref #93 - ph5)
- publish-kn na tag ancorada limpa (closes #90 - ph9)
- **ci:** publicar release na tag ancorada limpa (ref #90 - ph5)

### Documentation
- **cd:** publish-dev: host-dono e sanitizacao (ref #93 - ph3)
- **ci:** publish-kn: release na tag ancorada limpa (ref #90 - ph3)

### Testing
- **publish:** mutacao dirigida 3/3 morta no clone (ref #93 - ph7)
- **publish:** red: host-dono e sanitizacao no clone (ref #93 - ph4)
- **ci:** mutacao dirigida 3/3 morta no publish-kn (ref #90 - ph7)
- **ci:** red: exigir tag ancorada limpa no publish-kn (ref #90 - ph4)

### Maintenance
- **publish-dev:** resolver dono por host e sanitizar credenciais no clone (closes #93)' (#94) from fix/93-clone-usa-o-dono-lumenpink-no-host-da-gambi-onde-o-dono-e into main
- **publish:** formatar crate_publish com rustfmt (ref #93 - ph8)
- **ci:** publicar release versionada na tag ancorada limpa (closes #90)' (#92) from fix/90-publish-kn-publica-na-tag-ancorada-da-release-limpa-na into main
- **release:** selo da release limpa 0.1.0 (tag v0.1.0 já ancorada)' (#91) from release/0.1.0 into main

## [Unreleased]

### Fixed
- **publish:** `build_clone_url` em `src/cd/crate_publish.rs` resolve o dono canônico pelo host (`gambi.2lp.in` → `lumen`, `github.com` → `lumenpink`) e `crate_publish::git` sanitiza credenciais embutidas em URLs HTTP/HTTPS como `***` nos erros/logs de clone (closes #93 - ph9)
- **ci:** passo `Publish versioned release` de `.github/workflows/ci.yml` passa a publicar exclusivamente na tag ancorada `v<X.Y.Z>` de release limpa existente no espelho `origin`, via `--verify-tag`, encerrando sem criar tag em versões `-dev` ou sem tag espelhada (closes #90 - ph9)

## [0.1.0] - 2026-12-23

### Features
- curadoria da Banca encadeada na delivery (receita declarada + PR) (closes #78 - ph9)
- **cd:** curadoria da Banca: payload, livro-razão, integração por PR e kn curate + encadeamento na delivery (ref #78 - ph5)
- delivery de site com Worker a partir do manifesto ci_ready (closes #77 - ph9)
- **cd:** delivery de site com Worker do manifesto ci_ready: guarda cd, digest, layout e PUT com módulo (ref #77 - ph5)
- **cd:** delivery da Pratilera prepara o APK: idempotencia pra fabrica, zipalign+apksigner pro descartavel, recusa de terceiro e gates de versao canonica (ref #75 - ph5)
- cascata sem check local — bump vira PR, merge via forja com verde (closes #60)
- A cascata de bumps do Kombinat trocou de portão: saiu a pré-validação por compilação local e o push direto na main; entrou o PR na forja com merge via API somente com o verde lido no run — as decisões dos complementos 5 e 6 da Lumen (2026-12-15), aplicando lumen/gost#62 e lumen/gost#67. Resumo: o bump de cada downstream (caminhos Cargo e GOST) agora é commitado na branch `cascade/bump-<pacote>-<versão>`, empurrado pra forja e aberto como PR contra a main; o Kombinat acompanha o status combinado do commit do PR com orçamento de espera configurável e, só com `success`, dispara o merge pela API da Forgejo e relê o PR para confirmar — o estado da forja é a verdade. CI vermelha não mergeia, não retenta em loop e é reportada com o PR e os contextos/URLs do run, deixando o PR aberto e visível na forja; espera esgotada sem veredito também é reportada, sem integração. Nenhuma compilação de rotina resta no caminho do bump: o `cargo update` permanece porque produz o `Cargo.lock` que o PR carrega — e ele não compila nada. Solução: em `src/cd/cascade.rs`, o bloco de pré-validação por compilação do mutador Cargo foi removido e `clone_commit_and_push` foi substituída pela porta `BumpForge` (GOST-27) com a implementação de produção `ForgejoBumpForge` (auth `token` no padrão do arquivo; criar-ou-reusar PR aberto da mesma branch, ler `GET /commits/{sha}/status`, mergear via `POST /pulls/{n}/merge` e reler `merged`), pelo `await_ci_and_merge` (verde → merge confirmado ou erro nomeado; vermelho → `BumpOutcome::Red` sem merge; pendente além do orçamento → `Pending`) e por `clone_commit_and_open_pr[_with_url]` (clone, branch, mutador, commit, push da branch, PR, espera); `execute_cascade` trata o `BumpOutcome` tipado nos dois caminhos — `Merged`/`DryRun` contam como atualizados, `NoChanges` passa, `Red`/`Pending` são reportados com PR e run identificados sem contar, e no caminho GOST um erro de bump deixou de abortar a cascata inteira (passou a ser reportado por repo, como no Cargo). O orçamento de espera é configurável por `KOMBINAT_CASCADE_CI_ATTEMPTS` (padrão 40) e `KOMBINAT_CASCADE_CI_INTERVAL_SECS` (padrão 30). Decisões Recusadas: remover só a verificação local e manter o push na main — sem o PR não há onde o portão novo morar, e o push direto continuaria ferindo o merge exclusivo da forja (gost#67). Remover também o `cargo update` e deixar o lockfile pra CI — o PR do bump deve nascer autocontido, com manifesto e lockfile coerentes; a CI valida o bump, não o produz. Retentar o bump em loop quando a CI fica vermelha — falha de cascata tem de virar PR vermelho explícito e visível na forja, não insistência silenciosa em casa; quem corrige é a operadora, sobre o PR aberto. Ler o verde no GitHub em vez da forja — o merge é ato da forja e é o status combinado dela que governa os portões dela (complemento 6); os checks do GitHub são a mesma suíte espelhada, mas a verdade operacional do merge mora na forja. Validação: prova de vermelho da fase 4 executada pelo portão do cccp#207 (trailer `Red-Proof: pre=76490c4a7f1d tests=9` no commit da fase 4); suíte nova `tests/cascade_pr_spec.rs` com 13 testes verdes — verde de primeira mergeia via forja, pendente-pendente-verde espera dormindo entre consultas e mergeia, vermelho nunca mergeia e carrega o run identificado, pendente eterno esgota o orçamento sem mergear, merge não confirmado pela forja é erro, erro de leitura de status se propaga sem merge, orçamento zero ainda consulta uma vez, nome de branch e parses dos payloads da forja, fluxo git completo contra um remote local provando branch empurrada com o bump e a main intocada, bump sem diff sem PR, dry-run sem push nem PR, vermelho ponta a ponta com a branch aberta e a main intocada, e a regressão de fonte que garante a ausência da invocação de verificação por compilação e do push direto na main em `cascade.rs`; suítes existentes da cascata verdes (`cascade_spec` 14, `schema_cascade_test`) e suíte completa do repositório verde (138 testes na fase 5); `cargo fmt --check` limpo e clippy sem avisos em `cascade.rs`. A prova viva (primeira cascata real abrindo PR e mergeando com o verde da forja) é aceite operacional da operadora: o comportamento está provado contra remote git local de verdade e dublê da porta da forja que registra cada chamada. Spec permanente em `docs/specs/spec-60-cascata-sem-check-local.md` e fluxo documentado em `docs/cd-orchestrator.md` §17. (closes #60 - ph9)
- **cd:** cascata sem check local: bump vira PR e mergeia via forja com verde (ref #60 - ph5)
- kn redistribute — artefatos das releases do GitHub pros destinos de casa (closes #59)
- O Kombinat ganhou a fonte que faltava na camada de artefatos compilados: as releases públicas do GitHub, no formato canônico do perfil Kollontai §5.5 (lumen/gost-profile-kollontai#35). Resumo: o comando novo `kn redistribute --repo <dono>/<nome> --channel <dev|stable> [--version <v>]` busca as releases do repo na API pública do GitHub (sem autenticação, como manda o formato), seleciona a release do canal — estável somente na tag `v<versão>`, nunca prerelease; dev na única prerelease rolante de tag `dev` —, classifica os artefatos pelos destinos declarados no `delivery.toml` do projeto e os redistribui pra Banca e pra Pratilera, com idempotência por (app, versão, SHA-256 do artefato): reprocessar a mesma release não duplica entrega em nenhum destino, e a mesma versão com bytes novos é artefato novo e é entregue. Solução: módulo novo `src/cd/github_artifacts.rs` com o parse puro das releases (`parse_releases_json`), a seleção pelo formato (`select_release`, com erros nomeados para versão ausente, release não encontrada e canal inválido), a extração de versão do nome canônico do artefato (`asset_version`, usada no canal dev; no estável a versão da tag é autoritativa), o plano puro de redistribuição (`plan_redistribution`: `.apk` → Pratilera quando há `[mobile]`; nome com plataforma declarada em `[binaries].platforms` → Banca; o resto fica fora do plano), o livro-razão persistido `DeliveredLedger` (JSON, carrega/salva, primeira passada sem arquivo é livro vazio) e o executor `redistribute`, que baixa cada artefato por um fetcher injetável (produção: `download_asset` via ureq, sem auth), calcula o SHA-256, pula o que o livro já registra e entrega o resto pelas funções existentes dos destinos — `publish_binary_to_banca` (canal `stable`/`nightly`) e `publish_apk` (que regenera o `packages.json` da Pratilera) — registrando cada entrega no livro; destino planejado sem o sink correspondente é erro nomeado de fiação, nunca entrega silenciosa pela metade. A CLI carrega o `DeliveryConfig` do `--dir` pela mesma carga do `kn delivery`, monta os sinks reais (R2 da Banca por env, config da Pratilera com retenção do `[mobile]`) e salva o livro ao fim. Decisões Recusadas: frente nova dentro do `kn delivery` — ele opera o staging local da Gambi de um repo; a fonte GitHub é externa, por repo e canal, com idempotência própria; os destinos são os mesmos e são reusados, a frente é que é outra. Confiar só na idempotência interna dos destinos — a Banca faz upsert por (app, versão, plataforma) e a Pratilera substitui a mesma versão, mas o critério do ticket é por versão + SHA do artefato: sem o livro, um rebuild com bytes diferentes seria indistinguível de duplicata e o reenvio aconteceria sem registro; o livro torna a não-duplicação observável e uniforme pros dois destinos. Incluir imagens de contêiner ou pacotes de site — fora do escopo declarado: imagens vão direto ao GHCR e sites seguem no registro da Gambi via Gossnab. Validação: prova de vermelho da fase 4 executada pelo portão do cccp#207 (trailer `Red-Proof: pre=e3aacb577085 tests=6` no commit da fase 4); suíte `tests/github_artifacts_spec.rs` com 10 testes verdes — seleção de release pelo formato (prerelease com tag de versão recusada pro estável), extração de versão dos nomes canônicos (APK da La Craia e tarball de ferramenta), classificação do plano por seção presente/ausente e por nomeação no dev, ponta a ponta com fetcher e BancaStore falsos provando o artefato estável byte a byte na Banca com o manifesto atualizado, o APK dev regenerando o índice da Pratilera com a versão extraída e o binário dev na Banca em `nightly`, reprocessamento integral sem nenhum PUT novo e com o índice intacto, rebuild com bytes novos da mesma versão entregue de novo (e só ele), livro-razão com ida e volta em disco, sink ausente como erro e o parse da CLI; suíte completa do repositório verde (125 testes na fase 5, mais os da fase 7); `cargo fmt --check` limpo e clippy sem avisos no código novo. A prova viva contra o GitHub real (primeira release pública de um repo da fábrica no formato canônico) é aceite operacional: o comportamento está provado com fixtures fiéis da API e os destinos reais em memória. Spec permanente em `docs/specs/spec-59-redistribuicao-artefatos-github.md` e fluxo documentado em `docs/cd-orchestrator.md` §16. (closes #59 - ph9)
- **cd:** kn redistribute: artefatos das releases do GitHub pros destinos de casa (ref #59 - ph5)
- kn publish crate — publish da dev sob despacho (closes #58)
- O Kombinat agora executa a sua ponta do contrato de publicação da dev: sob despacho do Gossnab (lumen/gossnab#94, contrato postado nos dois tickets antes das implementações), publica a crate dev no registro Cargo da Gambi a partir do commit exato que os checks verdes aprovaram — e se recusa a publicar qualquer outra coisa. Resumo: o subcomando novo `kn publish crate --repo <dono>/<nome> --sha <sha40>` (exatamente os argumentos que o despacho do #94 emite) confere o despacho vivo na API do Gossnab antes de qualquer efeito, faz o checkout exato do SHA a partir do repo na Gambi com conferência `rev-parse HEAD == SHA`, e roda `cargo publish --no-verify --registry gambi` naquele commit; SHA inexistente ou divergente falha sem publicar, e sem despacho correspondente não há clone nem publish. Solução: módulo novo `src/cd/crate_publish.rs` com as validações puras (`parse_repo_full_name`, `validate_sha`), a guarda `dispatch_authorizes` (casa exata de app/kind `publish-dev`/version, status `pending` ou `running` — o despacho vivo que disparou a execução; status encerrado não autoriza invocação nova), a consulta `fetch_publish_dispatches` sobre `GET /api/v1/dispatches` do Gossnab (inalcançável também é recusa, fail-closed, com `ERR_CRATE_PUBLISH_GOSSNAB_UNREACHABLE`), o `checkout_exact_sha` (clone completo com a URL autenticada no padrão da cascata, checkout e conferência de HEAD, repetível para retry), a leitura do pacote/versão do manifesto do checkout para o relatório, e a orquestração `publish_dev_crate` com o executor de publish injetável — produção é o `cargo_publish_runner`, que roda o cargo real; a CLI (`src/cli.rs`) ganhou `PublishCommands::Crate` com `--repo`, `--sha`, `--forge` (env `GAMBI_URL`) e `--gossnab-url` (padrão: `resolve_gossnab_url` existente), imprimindo cada etapa só depois da operação correspondente, no padrão do #54. Decisões Recusadas: reusar `publish banca` ou `publish artifact` com flags — eles publicam arquivos no R2; crate publica código-fonte versionado num registro Cargo a partir de um commit, semântica e destino diferentes. Confiar que só o Gossnab invoca o comando — invocação manual ou agendada publicaria dev sem checks verdes; a consulta ao despacho é barata, usa a API que já existia e transforma o critério "sem despacho, sem publish" em guarda executável, não convenção. Clone raso da branch padrão com checkout posterior — o SHA despachado pode não ser a ponta da branch (merge recém-espelhado, corrida com push novo) e o objeto pode nem existir no clone raso; os repos da fábrica são pequenos e o clone completo é simples e correto. Publicar com verificação do cargo (sem `--no-verify`) — retestaria no publish o que o GitHub já aprovou naquele SHA, contra o contrato: o Kombinat publica o SHA testado, não outro. Validação: prova de vermelho da fase 4 executada pelo portão do cccp#207 (trailer `Red-Proof: pre=ec24e22dc503 tests=8` no commit da fase 4); suíte `tests/crate_publish_spec.rs` com 12 testes verdes — validações de repo/SHA, matriz exata da guarda (status encerrado, SHA/app/kind diversos e lista vazia não autorizam), parse da resposta de dispatches ignorando campos extras, checkout real em repo local de dois commits pousando exatamente em cada SHA com o conteúdo do commit certo, publish ponta a ponta com executor falso que observa `HEAD == SHA despachado` e o manifesto daquele commit no instante do publish, recusa sem despacho com o executor jamais invocado, SHA fantasma com despacho falhando antes do executor, repo despachado que não é crate recusado com erro nomeado, checkout repetível, URLs de clone com e sem token e o parse da CLI com os argumentos do contrato; suíte completa do repositório verde (115 testes antes da fase 7, mais os 4 novos); `cargo fmt --check` limpo e clippy sem avisos no código novo (persistem avisos pré-existentes de manifesto sobre dependências não usadas). Nenhum publish real foi executado neste ciclo: a escrita no registro é ato credenciado e a prova é o comportamento com o executor falso sobre um repo de verdade; a prova viva ponta a ponta (webhook → despacho → publish no registro) depende do Gossnab atualizado em produção e do segredo do webhook configurado, aceite operacional da operadora. Spec permanente em `docs/specs/spec-58-publish-dev-sob-despacho.md` e contrato documentado em `docs/cd-orchestrator.md` §15. (closes #58 - ph9)
- **cd:** kn publish crate: publish da dev sob despacho, so o SHA aprovado (ref #58 - ph5)
- **cascade:** disparar rebuild do gossnab quando kombinat for publicado
- barreira topologica e bump consolidado (closes #50 - ph9)
- assinatura APK e indice Pratilera no R2 (closes #35 - ph9)
- cancelar runs ativas do gost-ci no cascade (closes #37 - ph9)
- R2 SigV4, CF Pages Direct Upload e [binaries] (closes #34 - ph9)
- implementar kn cascade (Cargo, GOST e gost-ci) (closes #32 - ph9)
- remover kn dispatch e habilitar delivery remoto (closes #31 - ph9)
- download e desempacotamento de staging (closes #25 - ph9)
- **cd:** quality gate e conformidade estrita (ref #25 - ph8)
- **cd:** testes de mutacao para download e staging (ref #25 - ph7)
- **cd:** download e unpack de pacotes de staging (ref #25 - ph5)
- **cd:** testes de download e unpack de staging (ref #25 - ph4)
- **cd:** especificar consumo de staging (ref #25 - ph3)
- interpretar delivery.toml por presenca ativa (closes #23 - ph9)
- adicionar testes de mutacao de delivery (ref #23 - ph6)
- implementar modelo declarativo delivery.toml (ref #23 - ph5)
- adicionar teste vermelho de delivery.toml (ref #23 - ph4)
- especificar modelo declarativo delivery.toml (ref #23 - ph3)
- executar deploy remoto via ssh com rollback (closes #22 - ph9)
- adicionar testes de mutacao de ssh deploy (ref #22 - ph6)
- implementar deploy remoto ssh e rollback (ref #22 - ph5)
- adicionar teste vermelho de deploy remoto ssh (ref #22 - ph4)
- especificar deploy remoto ssh probe e rollback (ref #22 - ph3)
- publicar sites estaticos no cloudflare pages (closes #21 - ph9)
- adicionar testes de mutacao de pages (ref #21 - ph6)
- implementar publicacao de sites cloudflare pages (ref #21 - ph5)
- adicionar teste vermelho de cloudflare pages (ref #21 - ph4)
- especificar publicacao de sites cloudflare pages (ref #21 - ph3)
- publicar artefatos genericos no r2 (closes #20 - ph9)
- adicionar testes de mutacao de artifacts (ref #20 - ph6)
- implementar publicacao de artefatos genericos r2 (ref #20 - ph5)
- adicionar teste vermelho de artifacts r2 (ref #20 - ph4)
- especificar publicacao de artefatos genericos r2 (ref #20 - ph3)
- publicar binarios no r2 e sincronizar banca (closes #19 - ph9)
- adicionar testes de mutacao de banca (ref #19 - ph6)
- implementar publicacao e retencao na banca (ref #19 - ph5)
- adicionar teste vermelho de banca e r2 (ref #19 - ph4)
- especificar banca r2 e manifesto central (ref #19 - ph3)
- assinar e publicar apks na pratilera (closes #18 - ph9)
- adicionar testes de mutacao de pratilera (ref #18 - ph6)
- implementar assinatura de apk e pratilera (ref #18 - ph5)
- adicionar teste vermelho de pratilera (ref #18 - ph4)
- especificar assinatura e retencao de apk (ref #18 - ph3)
- implementar retencao r2 e deploy com rollback (closes #15 - ph9)
- **cd:** implementar retencao r2 e deploy com rollback (ref #15 - ph5)
- integrar motor hibrido webhooks e polling (closes #14 - ph9)
- **ingress:** integrar motor hibrido webhooks e polling (ref #14 - ph5)
- implementar parser e subcomandos kn (closes #13 - ph9)
- **cli:** implementar parser e subcomandos kn (ref #13 - ph5)
- incorporar atalho kn (closes #12 - ph9)
- **cli:** incorporar atalho kn (ref #12 - ph5)
- deploy continuo de stacks conteinerizadas ssh (closes #8 - ph9)
- deploy continuo de stacks via ssh (ref #8 - ph5)
- testes para orquestracao ssh de stacks (ref #8 - ph4)
- especificar deploy remoto de stacks via ssh (ref #8 - ph3)
- despacho de binarios e purga de staging (closes #7 - ph9)
- despacho de binarios e purga de staging (ref #7 - ph5)
- testes para despacho e purga de staging (ref #7 - ph4)
- especificar despacho de artefatos e purga (ref #7 - ph3)
- fixar schemas externos e cascata de contratos (closes #10 - ph9)
- fixar schemas externos e cascata de contratos (ref #10 - ph5)
- testes para schemas externos e cascata (ref #10 - ph4)
- especificar governanca de contratos e cascata (ref #10 - ph3)
- migrar orquestracao para api do gossnab (closes #5 - ph9)
- **gossnab:** implementar cliente gossnab e purga (ref #5 - ph5)
- registrar urupema e cascata lauda (closes #4 - ph9)
- style: changelog e quality gate (#4) (ref #4 - ph7)
- test: mutantes de downstream urupema (#4) (ref #4 - ph6)
- feat: registrar urupema no kombinat.toml (#4) (ref #4 - ph5)
- test: red test downstream urupema no grafo (#4) (ref #4 - ph4)
- docs: spec urupema no grafo kombinat (#4) (ref #4 - ph3)
- concluir worker autonomo com isolamento (closes #3 - ph9)
- feat(worker): implementar auditoria e atualizacao (ref #3 - ph5)
- test(worker): testes para isolamento e atualizacao (ref #3 - ph4)
- docs(spec): definir worker autonomo e isolamento (ref #3 - ph3)
- concluir grafo declarativo e version pinning (closes #2 - ph9)
- style: formatar codigo com cargo fmt (ref #2 - ph6)
- feat: parser e resolucao de grafo e pinning (ref #2 - ph5)
- test(graph): adicionar testes para grafo e pinning (ref #2 - ph4)
- docs(spec): definir grafo declarativo e pinning (ref #2 - ph3)
- concluir ingress http e idempotencia (closes #1 - ph9)
- style: formatar codigo conforme cargo fmt (ref #1 - ph6)
- feat(ingress): implementar endpoints e idempotencia (ref #1 - ph5)
- test: ingress http e idempotencia (ref #1 - ph4)
- docs(spec): definir ingress http e idempotencia (ref #1 - ph3)

### Bug Fixes
- fix(cd): PUT do Worker inclui o binding de assets do wrangler.jsonc (closes #86 - ph9)
- **cd:** PUT do Worker inclui o binding de assets declarado no wrangler.jsonc (assets_binding no parser e no WorkerScript, entrada type:assets no metadata) (ref #86) (ref #86 - ph5)
- fix(cd): download do bundle de site em streaming, sem teto de 10 MiB (closes #84 - ph9)
- **cd:** download do bundle em streaming pra ficheiro temporário, digest sobre o stream e despacho por ficheiro (§22) (ref #84 - ph5)
- conferência de despacho do publish crate autenticada via GossnabClient (closes #73 - ph9)
- **cd:** conferência de despacho do publish via GossnabClient autenticado (ref #73 - ph5)
- binário versionado na entrega da Pratilera (closes #70 - ph9)
- **cd:** chore(cd): changelog do binário versionado da Pratilera (ref #70) (ref #70 - ph8)
- **cd:** test(cd): fronteira do ler-modificar-escrever do índice e mutação dirigida (ref #70) (ref #70 - ph7)
- **cd:** feat(cd): entrega da Pratilera publica binário versionado e índice com revalidação (ref #70) (ref #70 - ph5)
- **cd:** test(cd): contrato do binário versionado e do Cache-Control assinado (ref #70) (ref #70 - ph4)
- **cd:** docs(cd): spec do nome de binário versionado na entrega da Pratilera (ref #70) (ref #70 - ph3)
- **gossnab-client:** notify_deployment no contrato canônico, chamado ao fim da entrega (closes #53)
- notify_deployment no contrato canônico, chamado na entrega (closes #53 - ph9)
- test(gossnab-client): mutantes e fronteiras do notify_deployment (ref #53) (ref #53 - ph7)
- fix(gossnab-client): notify_deployment no contrato canônico, rota /api/v1, token goss_svc_ e chamada ao fim da entrega (ref #53) (ref #53 - ph5)
- test(gossnab-client): contrato do notify_deployment e chamada na entrega (ref #53) (ref #53 - ph4)
- docs(gossnab-client): arquivo da spec-53 (spec permanente do ticket) (ref #53) (ref #53 - ph3)
- docs(gossnab-client): spec do notify_deployment no contrato canônico e chamado na entrega (ref #53) (ref #53 - ph3)
- kn sem saída de fachada: status/sync/publish banca reais (closes #54 - ph9)
- **cli:** status/sync reais via Gossnab e publish banca executando o fluxo (ref #54 - ph5)
- **ci:** publicar kn tambem com versao unica para webhook
- **cascade:** ordenar dependencias gambi com BTreeSet
- **cascade:** consolidar cargo update e barreira de pinamento
- apontar repo.address para pratilera.2lp.in (closes #48 - ph9)
- publicar apk em pratilera/ com versionCode real (closes #46 - ph9)
- adiar purga de staging ao fim do delivery (closes #45 - ph9)
- adiar purga de staging para final do delivery (ref #45 - ph5)
- testar nao purga imediata de site (ref #45 - ph4)
- spec de purga transacional de site.tar.gz (ref #45 - ph3)
- mapear usuario ssh ubuntu para obione e obitwo (closes #44 - ph9)
- resolver usuario ssh ubuntu para obione e obitwo (ref #44 - ph5)
- testar mapeamento de usuario ssh por no (ref #44 - ph4)
- spec de mapeamento de usuario ssh por no (ref #44 - ph3)
- preservar pacotes na forja com purge false (closes #43 - ph9)
- propagar erro de entrega no kn delivery (closes #42 - ph9)
- formatar linha longa no cli (closes #41 - ph9)
- formatar linha longa no cli (ref #41 - ph4)
- especificar formatacao rustfmt no cli (ref #41 - ph3)
- propagar erro de entrega no kn delivery (closes #39 - ph9)
- desacoplar auto-deploy do gossnab via nohup (closes #38 - ph9)
- Workers Static Assets em [sites] e probe SSH (closes #36 - ph9)
- tag estavel so GOST; liberar -dev nos demais (closes #33 - ph9)
- instalar hook antes do cccp check no CI (closes #30 - ph9)

### Refactoring
- gravar apks apenas sob pratilera/ no r2 (closes #47 - ph9)
- purga de elementos obsoletos no kombinat (closes #27 - ph9)
- purgar gostver regras e delivery (closes #26 - ph9)
- **gost:** quality gate e conformidade estrita (ref #26 - ph8)
- **gost:** testes de mutacao de rules e delivery (ref #26 - ph7)
- **gost:** purgar gostver regras e delivery (ref #26 - ph5)
- **gost:** testes de purga de gostver e delivery (ref #26 - ph4)
- **gost:** especificar purga de gostver e delivery (ref #26 - ph3)
- purgar modulos arcaicos de grafo e worker (closes #24 - ph9)
- **cd:** quality gate e conformidade estrita (ref #24 - ph8)
- **cd:** testes de mutacao para purga arcaica (ref #24 - ph7)
- **cd:** purgar modulos arcaicos de grafo e worker (ref #24 - ph5)
- **cd:** especificar purga de modulos arcaicos (ref #24 - ph3)
- purgar manifestos de containerizacao (closes #17 - ph9)
- **docker:** purga de dockerfile e compose (ref #17 - ph5)
- converter kombinat em cli puro (closes #16 - ph9)
- **arch:** purgar daemon e converter em cli (ref #16 - ph5)

### Documentation
- **cd:** contrato §20: binding de assets explícito no PUT do Worker (nome do wrangler.jsonc); premissa do implícito aposentada (ref #86) (ref #86 - ph3)
- **cd:** contrato: download do bundle de site em streaming, digest sobre o stream (§22) (ref #84 - ph3)
- **cd:** contrato: curadoria da Banca encadeada na delivery, receita declarada e PR na forja (ref #78 - ph3)
- **ci:** contrato de CI no desenho novo: workflow unico no GitHub, publish do kn via releases, .forgejo aposentado (ref #72 - ph3)
- **cd:** contrato: delivery de site com Worker a partir do manifesto ci_ready (ref #77 - ph3)
- **cd:** contrato: preparo e gates de assinatura de APK na delivery da Pratilera (ref #75 - ph3)
- **cd:** contrato da conferência de despacho autenticada no publish da dev (ref #73 - ph3)
- **cd:** especificar a cascata sem check local, com PR e merge via forja (ref #60 - ph3)
- **cd:** especificar a redistribuicao de artefatos das releases do GitHub (ref #59 - ph3)
- **cd:** especificar o publish da dev sob despacho (ref #58 - ph3)
- **cli:** especificar status/sync/publish banca reais sem fachada (ref #54 - ph3)
- **docker:** documentar execucao cli pura no readme (ref #17 - ph3)
- **arch:** especificar conversao em cli puro (ref #16 - ph3)
- consolidar documentacao viva de cd (closes #9 - ph9)
- adicionar teste para doc viva de cd (ref #9 - ph4)
- consolidar documentacao viva de cd (ref #9 - ph3)
- **gossnab:** especificar integracao gossnab e cd (ref #5 - ph3)

### Testing
- **cd:** mutação dirigida 3/3 morta (binding não empurrado, nome hardcoded, parser cego) + registo nos testes; cccp mutate quebrado pelo cccp#238 (ref #86) (ref #86 - ph7)
- **cd:** vermelho: PUT sem o binding de assets declarado (campo assets_binding, corpo com type:assets, sem binding quando não declarado, _headers/_redirects na coleta) (ref #86) (ref #86 - ph4)
- **cd:** mutação dirigida 3/3 morta (read_to_vec de volta, digest desligado, stream sem hasher) + registo nos testes (ref #84 - ph7)
- **cd:** vermelho: contrato do download em streaming (bundle >10 MiB, digest sobre o stream, erro HTTP nomeado, despacho por ficheiro) (ref #84 - ph4)
- **cd:** mutação dirigida 3/3 morta (chave sem canal, registo em erro, integração sempre NoChanges) + PrOpened fora do livro (ref #78 - ph7)
- **cd:** vermelho: contrato da curadoria (payload, livro-razão, integração por PR) (ref #78 - ph4)
- **ci:** teste de contrato no desenho novo: workflow unico no GitHub com publish-kn via releases (red) (ref #72 - ph4)
- **cd:** mutação dirigida 3/3 morta (guarda cd, digest, content-type do módulo) + cobertura de run_worker_first ausente; cccp mutate quebrado nesta versão (cargo mutants --in-diff sem argumento) (ref #77 - ph7)
- **cd:** vermelho: contrato da delivery de site com Worker (manifesto, guarda, digest, multipart) (ref #77 - ph4)
- **cd:** mutacao no diff: 16 mutantes (4 mortos, 3 inviaveis, 9 sobreviventes nos caminhos reais de ferramenta); testes da classificacao apertados e rerun do subconjunto 4 mortos, 1 inviavel, 0 sobreviventes (ref #75 - ph7)
- **cd:** contrato do preparo e dos gates de assinatura da delivery (vermelho) (ref #75 - ph4)
- **cd:** mutação restrita ao diff: 3 mutantes, 2 mortos, 1 inviável (ref #73 - ph7)
- **cd:** teste vermelho da conferência de despacho autenticada (ref #73 - ph4)
- **cd:** mutantes e fronteiras da cascata com PR (ref #60 - ph7)
- **cd:** testes da cascata com PR do bump e portao na CI (ref #60 - ph4)
- **cd:** mutantes e fronteiras da redistribuicao de artefatos (ref #59 - ph7)
- **cd:** testes da redistribuicao de artefatos das releases do GitHub (ref #59 - ph4)
- **cd:** mutantes e fronteiras do publish da dev (ref #58 - ph7)
- **cd:** testes do publish da dev sob despacho (ref #58 - ph4)
- **cli:** adicionar a suíte anti-fachada que faltou no commit anterior (ref #54 - ph4)
- **cli:** testes anti-fachada para status/sync/publish banca (vermelho) (ref #54 - ph4)
- **docker:** validar mutacoes de readme e manifestos (ref #17 - ph7)
- **docker:** red test de purga de manifestos (ref #17 - ph4)
- **arch:** validar mutacoes de flags legadas (ref #16 - ph7)
- **arch:** red test rejeitando comando daemon (ref #16 - ph4)
- **gossnab:** adicionar testes de mutacao em gossnab (ref #5 - ph7)
- **gossnab:** adicionar teste do cliente gossnab (ref #5 - ph4)

### Maintenance
- **cd:** PUT do Worker inclui o binding de assets declarado no wrangler.jsonc (closes #86)' (#89) from fix/86-put-do-worker-omite-o-binding-de-assets-declarado-no-wrangler-jsonc-env-assets-undefined-500-1101-em-todo-site-com-assets-binding into main
- **cd:** download do bundle de site em streaming — sem o teto de 10 MiB (closes #84)' (#85) from fix/84-download-do-bundle-de-site-em-streaming-o-teto-de-10-mib-do-cliente-http-aborta-bundles-reais-47-mib-da-banca into main
- remover .forgejo/workflows (checks só no GitHub)' (#83) from chore/72-remover-forgejo-workflows-checks-so-no-github into main
- **cd:** destino da curadoria da Banca pós-Forgejo Actions (closes #78)' (#82) from feat/78-destino-da-curadoria-da-banca-pos-forgejo-actions-substituto-do-curate-and-deploy into main
- **cd:** delivery de site com Worker — bundle do manifesto ci_ready e publicação de script+assets (closes #77)' (#81) from feat/77-delivery-de-site-com-worker-bundle-do-manifesto-ci-ready-e-publicac into main
- workflow unico no GitHub, kn via releases, .forgejo removido (closes #72 - ph9)
- **ci:** workflow unico no GitHub com publish-kn via releases do repo; .forgejo/workflows removido (ref #72 - ph5)
- **cd:** higiene: formatação (ref #77 - ph8)
- **pratilera:** delivery assina APK sem a assinatura da fábrica, com gates de assinante e de versão canônica (closes #75)' (#76) from feat/75-delivery-assina-apk-sem-a-assinatura-da-fabrica-zipalign-apksigner-com-gates-de-assinante-e-de-versa into main
- **publish:** conferência de despacho do kn publish crate sem autenticação (14 publish-dev falhados)' (#74) from fix/73-conferencia-de-despacho-do-kn-publish-crate-sem-autenticac into main
- **cd:** higiene: formatação do método de conferência no cliente (ref #73 - ph8)
- **cd:** nome de binário versionado na entrega da Pratilera (ref #70)' (#71) from fix/70-nome-de-binario-versionado-na-entrega-nome-esta into main
- **docs:** atualizar snapshot docs/external/gossnab.yaml pro OpenAPI pós-#82' (#68) from chore/snapshot-gossnab-openapi-pos-82 into main
- **docs:** atualizar snapshot docs/external/gossnab.yaml pro OpenAPI pós-#82
- espelho de checks no GitHub Actions e imagens gost-ci via GHCR (closes #65)' (#66) from ci/65-migracao-ci-externa-onda-2-espelho-de-checks-no-github-actions-e-imagens-gost-ci-via-ghcr into main
- espelho de checks no GitHub Actions e imagens gost-ci via GHCR (closes #65 - ph9)
- espelho de checks no GitHub Actions e imagem do publish via GHCR (ref #65)
- teste de contrato do espelho de checks no GitHub (ref #65)
- contrato do espelho de checks no GitHub e imagens via GHCR (ref #65)
- **cd:** fmt, clippy e docs da cascata com PR (ref #60 - ph8)
- **cd:** fmt, clippy e docs da redistribuicao de artefatos (ref #59 - ph8)
- **cd:** fmt, clippy e docs do publish da dev (ref #58 - ph8)
- sincronizar Cargo.lock, .gost e .gitignore (closes #49 - ph9)
- atualizar perfil lilya para 2.2.0 (closes #40 - ph9)
- atualizar perfil lilya para 2.2.0 (ref #40)
- especificar atualizacao para lilya 2.2.0 (ref #40)
- habilitar workflow_dispatch e publicar kn (closes #29 - ph9)
- publicar kn-linux-amd64 nos Generic Packages (closes #28 - ph9)
- alinhar conformidade gost 3.0 e lilya 2.1 (closes #11 - ph9)
- conteinerizar daemon kombinat com compose (closes #6 - ph9)
- conteinerizar daemon kombinat com compose (ref #6 - ph5)
- adicionar testes para docker e compose (ref #6 - ph4)
- especificar padrao de conteinerizacao (ref #6 - ph3)
- **deps:** sincronizar Cargo.lock com versao local
- **init:** initial scaffolding under GOST

## [0.2.0] - 2026-12-21

### Features
- **cd:** delivery da Pratilera prepara o APK: idempotencia pra fabrica, zipalign+apksigner pro descartavel, recusa de terceiro e gates de versao canonica (ref #75 - ph5)
- cascata sem check local — bump vira PR, merge via forja com verde (closes #60)
- A cascata de bumps do Kombinat trocou de portão: saiu a pré-validação por compilação local e o push direto na main; entrou o PR na forja com merge via API somente com o verde lido no run — as decisões dos complementos 5 e 6 da Lumen (2026-12-15), aplicando lumen/gost#62 e lumen/gost#67. Resumo: o bump de cada downstream (caminhos Cargo e GOST) agora é commitado na branch `cascade/bump-<pacote>-<versão>`, empurrado pra forja e aberto como PR contra a main; o Kombinat acompanha o status combinado do commit do PR com orçamento de espera configurável e, só com `success`, dispara o merge pela API da Forgejo e relê o PR para confirmar — o estado da forja é a verdade. CI vermelha não mergeia, não retenta em loop e é reportada com o PR e os contextos/URLs do run, deixando o PR aberto e visível na forja; espera esgotada sem veredito também é reportada, sem integração. Nenhuma compilação de rotina resta no caminho do bump: o `cargo update` permanece porque produz o `Cargo.lock` que o PR carrega — e ele não compila nada. Solução: em `src/cd/cascade.rs`, o bloco de pré-validação por compilação do mutador Cargo foi removido e `clone_commit_and_push` foi substituída pela porta `BumpForge` (GOST-27) com a implementação de produção `ForgejoBumpForge` (auth `token` no padrão do arquivo; criar-ou-reusar PR aberto da mesma branch, ler `GET /commits/{sha}/status`, mergear via `POST /pulls/{n}/merge` e reler `merged`), pelo `await_ci_and_merge` (verde → merge confirmado ou erro nomeado; vermelho → `BumpOutcome::Red` sem merge; pendente além do orçamento → `Pending`) e por `clone_commit_and_open_pr[_with_url]` (clone, branch, mutador, commit, push da branch, PR, espera); `execute_cascade` trata o `BumpOutcome` tipado nos dois caminhos — `Merged`/`DryRun` contam como atualizados, `NoChanges` passa, `Red`/`Pending` são reportados com PR e run identificados sem contar, e no caminho GOST um erro de bump deixou de abortar a cascata inteira (passou a ser reportado por repo, como no Cargo). O orçamento de espera é configurável por `KOMBINAT_CASCADE_CI_ATTEMPTS` (padrão 40) e `KOMBINAT_CASCADE_CI_INTERVAL_SECS` (padrão 30). Decisões Recusadas: remover só a verificação local e manter o push na main — sem o PR não há onde o portão novo morar, e o push direto continuaria ferindo o merge exclusivo da forja (gost#67). Remover também o `cargo update` e deixar o lockfile pra CI — o PR do bump deve nascer autocontido, com manifesto e lockfile coerentes; a CI valida o bump, não o produz. Retentar o bump em loop quando a CI fica vermelha — falha de cascata tem de virar PR vermelho explícito e visível na forja, não insistência silenciosa em casa; quem corrige é a operadora, sobre o PR aberto. Ler o verde no GitHub em vez da forja — o merge é ato da forja e é o status combinado dela que governa os portões dela (complemento 6); os checks do GitHub são a mesma suíte espelhada, mas a verdade operacional do merge mora na forja. Validação: prova de vermelho da fase 4 executada pelo portão do cccp#207 (trailer `Red-Proof: pre=76490c4a7f1d tests=9` no commit da fase 4); suíte nova `tests/cascade_pr_spec.rs` com 13 testes verdes — verde de primeira mergeia via forja, pendente-pendente-verde espera dormindo entre consultas e mergeia, vermelho nunca mergeia e carrega o run identificado, pendente eterno esgota o orçamento sem mergear, merge não confirmado pela forja é erro, erro de leitura de status se propaga sem merge, orçamento zero ainda consulta uma vez, nome de branch e parses dos payloads da forja, fluxo git completo contra um remote local provando branch empurrada com o bump e a main intocada, bump sem diff sem PR, dry-run sem push nem PR, vermelho ponta a ponta com a branch aberta e a main intocada, e a regressão de fonte que garante a ausência da invocação de verificação por compilação e do push direto na main em `cascade.rs`; suítes existentes da cascata verdes (`cascade_spec` 14, `schema_cascade_test`) e suíte completa do repositório verde (138 testes na fase 5); `cargo fmt --check` limpo e clippy sem avisos em `cascade.rs`. A prova viva (primeira cascata real abrindo PR e mergeando com o verde da forja) é aceite operacional da operadora: o comportamento está provado contra remote git local de verdade e dublê da porta da forja que registra cada chamada. Spec permanente em `docs/specs/spec-60-cascata-sem-check-local.md` e fluxo documentado em `docs/cd-orchestrator.md` §17. (closes #60 - ph9)
- **cd:** cascata sem check local: bump vira PR e mergeia via forja com verde (ref #60 - ph5)
- kn redistribute — artefatos das releases do GitHub pros destinos de casa (closes #59)
- O Kombinat ganhou a fonte que faltava na camada de artefatos compilados: as releases públicas do GitHub, no formato canônico do perfil Kollontai §5.5 (lumen/gost-profile-kollontai#35). Resumo: o comando novo `kn redistribute --repo <dono>/<nome> --channel <dev|stable> [--version <v>]` busca as releases do repo na API pública do GitHub (sem autenticação, como manda o formato), seleciona a release do canal — estável somente na tag `v<versão>`, nunca prerelease; dev na única prerelease rolante de tag `dev` —, classifica os artefatos pelos destinos declarados no `delivery.toml` do projeto e os redistribui pra Banca e pra Pratilera, com idempotência por (app, versão, SHA-256 do artefato): reprocessar a mesma release não duplica entrega em nenhum destino, e a mesma versão com bytes novos é artefato novo e é entregue. Solução: módulo novo `src/cd/github_artifacts.rs` com o parse puro das releases (`parse_releases_json`), a seleção pelo formato (`select_release`, com erros nomeados para versão ausente, release não encontrada e canal inválido), a extração de versão do nome canônico do artefato (`asset_version`, usada no canal dev; no estável a versão da tag é autoritativa), o plano puro de redistribuição (`plan_redistribution`: `.apk` → Pratilera quando há `[mobile]`; nome com plataforma declarada em `[binaries].platforms` → Banca; o resto fica fora do plano), o livro-razão persistido `DeliveredLedger` (JSON, carrega/salva, primeira passada sem arquivo é livro vazio) e o executor `redistribute`, que baixa cada artefato por um fetcher injetável (produção: `download_asset` via ureq, sem auth), calcula o SHA-256, pula o que o livro já registra e entrega o resto pelas funções existentes dos destinos — `publish_binary_to_banca` (canal `stable`/`nightly`) e `publish_apk` (que regenera o `packages.json` da Pratilera) — registrando cada entrega no livro; destino planejado sem o sink correspondente é erro nomeado de fiação, nunca entrega silenciosa pela metade. A CLI carrega o `DeliveryConfig` do `--dir` pela mesma carga do `kn delivery`, monta os sinks reais (R2 da Banca por env, config da Pratilera com retenção do `[mobile]`) e salva o livro ao fim. Decisões Recusadas: frente nova dentro do `kn delivery` — ele opera o staging local da Gambi de um repo; a fonte GitHub é externa, por repo e canal, com idempotência própria; os destinos são os mesmos e são reusados, a frente é que é outra. Confiar só na idempotência interna dos destinos — a Banca faz upsert por (app, versão, plataforma) e a Pratilera substitui a mesma versão, mas o critério do ticket é por versão + SHA do artefato: sem o livro, um rebuild com bytes diferentes seria indistinguível de duplicata e o reenvio aconteceria sem registro; o livro torna a não-duplicação observável e uniforme pros dois destinos. Incluir imagens de contêiner ou pacotes de site — fora do escopo declarado: imagens vão direto ao GHCR e sites seguem no registro da Gambi via Gossnab. Validação: prova de vermelho da fase 4 executada pelo portão do cccp#207 (trailer `Red-Proof: pre=e3aacb577085 tests=6` no commit da fase 4); suíte `tests/github_artifacts_spec.rs` com 10 testes verdes — seleção de release pelo formato (prerelease com tag de versão recusada pro estável), extração de versão dos nomes canônicos (APK da La Craia e tarball de ferramenta), classificação do plano por seção presente/ausente e por nomeação no dev, ponta a ponta com fetcher e BancaStore falsos provando o artefato estável byte a byte na Banca com o manifesto atualizado, o APK dev regenerando o índice da Pratilera com a versão extraída e o binário dev na Banca em `nightly`, reprocessamento integral sem nenhum PUT novo e com o índice intacto, rebuild com bytes novos da mesma versão entregue de novo (e só ele), livro-razão com ida e volta em disco, sink ausente como erro e o parse da CLI; suíte completa do repositório verde (125 testes na fase 5, mais os da fase 7); `cargo fmt --check` limpo e clippy sem avisos no código novo. A prova viva contra o GitHub real (primeira release pública de um repo da fábrica no formato canônico) é aceite operacional: o comportamento está provado com fixtures fiéis da API e os destinos reais em memória. Spec permanente em `docs/specs/spec-59-redistribuicao-artefatos-github.md` e fluxo documentado em `docs/cd-orchestrator.md` §16. (closes #59 - ph9)
- **cd:** kn redistribute: artefatos das releases do GitHub pros destinos de casa (ref #59 - ph5)
- kn publish crate — publish da dev sob despacho (closes #58)
- O Kombinat agora executa a sua ponta do contrato de publicação da dev: sob despacho do Gossnab (lumen/gossnab#94, contrato postado nos dois tickets antes das implementações), publica a crate dev no registro Cargo da Gambi a partir do commit exato que os checks verdes aprovaram — e se recusa a publicar qualquer outra coisa. Resumo: o subcomando novo `kn publish crate --repo <dono>/<nome> --sha <sha40>` (exatamente os argumentos que o despacho do #94 emite) confere o despacho vivo na API do Gossnab antes de qualquer efeito, faz o checkout exato do SHA a partir do repo na Gambi com conferência `rev-parse HEAD == SHA`, e roda `cargo publish --no-verify --registry gambi` naquele commit; SHA inexistente ou divergente falha sem publicar, e sem despacho correspondente não há clone nem publish. Solução: módulo novo `src/cd/crate_publish.rs` com as validações puras (`parse_repo_full_name`, `validate_sha`), a guarda `dispatch_authorizes` (casa exata de app/kind `publish-dev`/version, status `pending` ou `running` — o despacho vivo que disparou a execução; status encerrado não autoriza invocação nova), a consulta `fetch_publish_dispatches` sobre `GET /api/v1/dispatches` do Gossnab (inalcançável também é recusa, fail-closed, com `ERR_CRATE_PUBLISH_GOSSNAB_UNREACHABLE`), o `checkout_exact_sha` (clone completo com a URL autenticada no padrão da cascata, checkout e conferência de HEAD, repetível para retry), a leitura do pacote/versão do manifesto do checkout para o relatório, e a orquestração `publish_dev_crate` com o executor de publish injetável — produção é o `cargo_publish_runner`, que roda o cargo real; a CLI (`src/cli.rs`) ganhou `PublishCommands::Crate` com `--repo`, `--sha`, `--forge` (env `GAMBI_URL`) e `--gossnab-url` (padrão: `resolve_gossnab_url` existente), imprimindo cada etapa só depois da operação correspondente, no padrão do #54. Decisões Recusadas: reusar `publish banca` ou `publish artifact` com flags — eles publicam arquivos no R2; crate publica código-fonte versionado num registro Cargo a partir de um commit, semântica e destino diferentes. Confiar que só o Gossnab invoca o comando — invocação manual ou agendada publicaria dev sem checks verdes; a consulta ao despacho é barata, usa a API que já existia e transforma o critério "sem despacho, sem publish" em guarda executável, não convenção. Clone raso da branch padrão com checkout posterior — o SHA despachado pode não ser a ponta da branch (merge recém-espelhado, corrida com push novo) e o objeto pode nem existir no clone raso; os repos da fábrica são pequenos e o clone completo é simples e correto. Publicar com verificação do cargo (sem `--no-verify`) — retestaria no publish o que o GitHub já aprovou naquele SHA, contra o contrato: o Kombinat publica o SHA testado, não outro. Validação: prova de vermelho da fase 4 executada pelo portão do cccp#207 (trailer `Red-Proof: pre=ec24e22dc503 tests=8` no commit da fase 4); suíte `tests/crate_publish_spec.rs` com 12 testes verdes — validações de repo/SHA, matriz exata da guarda (status encerrado, SHA/app/kind diversos e lista vazia não autorizam), parse da resposta de dispatches ignorando campos extras, checkout real em repo local de dois commits pousando exatamente em cada SHA com o conteúdo do commit certo, publish ponta a ponta com executor falso que observa `HEAD == SHA despachado` e o manifesto daquele commit no instante do publish, recusa sem despacho com o executor jamais invocado, SHA fantasma com despacho falhando antes do executor, repo despachado que não é crate recusado com erro nomeado, checkout repetível, URLs de clone com e sem token e o parse da CLI com os argumentos do contrato; suíte completa do repositório verde (115 testes antes da fase 7, mais os 4 novos); `cargo fmt --check` limpo e clippy sem avisos no código novo (persistem avisos pré-existentes de manifesto sobre dependências não usadas). Nenhum publish real foi executado neste ciclo: a escrita no registro é ato credenciado e a prova é o comportamento com o executor falso sobre um repo de verdade; a prova viva ponta a ponta (webhook → despacho → publish no registro) depende do Gossnab atualizado em produção e do segredo do webhook configurado, aceite operacional da operadora. Spec permanente em `docs/specs/spec-58-publish-dev-sob-despacho.md` e contrato documentado em `docs/cd-orchestrator.md` §15. (closes #58 - ph9)
- **cd:** kn publish crate: publish da dev sob despacho, so o SHA aprovado (ref #58 - ph5)
- **cascade:** disparar rebuild do gossnab quando kombinat for publicado
- barreira topologica e bump consolidado (closes #50 - ph9)
- assinatura APK e indice Pratilera no R2 (closes #35 - ph9)
- cancelar runs ativas do gost-ci no cascade (closes #37 - ph9)
- R2 SigV4, CF Pages Direct Upload e [binaries] (closes #34 - ph9)
- implementar kn cascade (Cargo, GOST e gost-ci) (closes #32 - ph9)
- remover kn dispatch e habilitar delivery remoto (closes #31 - ph9)
- download e desempacotamento de staging (closes #25 - ph9)
- **cd:** quality gate e conformidade estrita (ref #25 - ph8)
- **cd:** testes de mutacao para download e staging (ref #25 - ph7)
- **cd:** download e unpack de pacotes de staging (ref #25 - ph5)
- **cd:** testes de download e unpack de staging (ref #25 - ph4)
- **cd:** especificar consumo de staging (ref #25 - ph3)
- interpretar delivery.toml por presenca ativa (closes #23 - ph9)
- adicionar testes de mutacao de delivery (ref #23 - ph6)
- implementar modelo declarativo delivery.toml (ref #23 - ph5)
- adicionar teste vermelho de delivery.toml (ref #23 - ph4)
- especificar modelo declarativo delivery.toml (ref #23 - ph3)
- executar deploy remoto via ssh com rollback (closes #22 - ph9)
- adicionar testes de mutacao de ssh deploy (ref #22 - ph6)
- implementar deploy remoto ssh e rollback (ref #22 - ph5)
- adicionar teste vermelho de deploy remoto ssh (ref #22 - ph4)
- especificar deploy remoto ssh probe e rollback (ref #22 - ph3)
- publicar sites estaticos no cloudflare pages (closes #21 - ph9)
- adicionar testes de mutacao de pages (ref #21 - ph6)
- implementar publicacao de sites cloudflare pages (ref #21 - ph5)
- adicionar teste vermelho de cloudflare pages (ref #21 - ph4)
- especificar publicacao de sites cloudflare pages (ref #21 - ph3)
- publicar artefatos genericos no r2 (closes #20 - ph9)
- adicionar testes de mutacao de artifacts (ref #20 - ph6)
- implementar publicacao de artefatos genericos r2 (ref #20 - ph5)
- adicionar teste vermelho de artifacts r2 (ref #20 - ph4)
- especificar publicacao de artefatos genericos r2 (ref #20 - ph3)
- publicar binarios no r2 e sincronizar banca (closes #19 - ph9)
- adicionar testes de mutacao de banca (ref #19 - ph6)
- implementar publicacao e retencao na banca (ref #19 - ph5)
- adicionar teste vermelho de banca e r2 (ref #19 - ph4)
- especificar banca r2 e manifesto central (ref #19 - ph3)
- assinar e publicar apks na pratilera (closes #18 - ph9)
- adicionar testes de mutacao de pratilera (ref #18 - ph6)
- implementar assinatura de apk e pratilera (ref #18 - ph5)
- adicionar teste vermelho de pratilera (ref #18 - ph4)
- especificar assinatura e retencao de apk (ref #18 - ph3)
- implementar retencao r2 e deploy com rollback (closes #15 - ph9)
- **cd:** implementar retencao r2 e deploy com rollback (ref #15 - ph5)
- integrar motor hibrido webhooks e polling (closes #14 - ph9)
- **ingress:** integrar motor hibrido webhooks e polling (ref #14 - ph5)
- implementar parser e subcomandos kn (closes #13 - ph9)
- **cli:** implementar parser e subcomandos kn (ref #13 - ph5)
- incorporar atalho kn (closes #12 - ph9)
- **cli:** incorporar atalho kn (ref #12 - ph5)
- deploy continuo de stacks conteinerizadas ssh (closes #8 - ph9)
- deploy continuo de stacks via ssh (ref #8 - ph5)
- testes para orquestracao ssh de stacks (ref #8 - ph4)
- especificar deploy remoto de stacks via ssh (ref #8 - ph3)
- despacho de binarios e purga de staging (closes #7 - ph9)
- despacho de binarios e purga de staging (ref #7 - ph5)
- testes para despacho e purga de staging (ref #7 - ph4)
- especificar despacho de artefatos e purga (ref #7 - ph3)
- fixar schemas externos e cascata de contratos (closes #10 - ph9)
- fixar schemas externos e cascata de contratos (ref #10 - ph5)
- testes para schemas externos e cascata (ref #10 - ph4)
- especificar governanca de contratos e cascata (ref #10 - ph3)
- migrar orquestracao para api do gossnab (closes #5 - ph9)
- **gossnab:** implementar cliente gossnab e purga (ref #5 - ph5)
- registrar urupema e cascata lauda (closes #4 - ph9)
- style: changelog e quality gate (#4) (ref #4 - ph7)
- test: mutantes de downstream urupema (#4) (ref #4 - ph6)
- feat: registrar urupema no kombinat.toml (#4) (ref #4 - ph5)
- test: red test downstream urupema no grafo (#4) (ref #4 - ph4)
- docs: spec urupema no grafo kombinat (#4) (ref #4 - ph3)
- concluir worker autonomo com isolamento (closes #3 - ph9)
- feat(worker): implementar auditoria e atualizacao (ref #3 - ph5)
- test(worker): testes para isolamento e atualizacao (ref #3 - ph4)
- docs(spec): definir worker autonomo e isolamento (ref #3 - ph3)
- concluir grafo declarativo e version pinning (closes #2 - ph9)
- style: formatar codigo com cargo fmt (ref #2 - ph6)
- feat: parser e resolucao de grafo e pinning (ref #2 - ph5)
- test(graph): adicionar testes para grafo e pinning (ref #2 - ph4)
- docs(spec): definir grafo declarativo e pinning (ref #2 - ph3)
- concluir ingress http e idempotencia (closes #1 - ph9)
- style: formatar codigo conforme cargo fmt (ref #1 - ph6)
- feat(ingress): implementar endpoints e idempotencia (ref #1 - ph5)
- test: ingress http e idempotencia (ref #1 - ph4)
- docs(spec): definir ingress http e idempotencia (ref #1 - ph3)

### Bug Fixes
- conferência de despacho do publish crate autenticada via GossnabClient (closes #73 - ph9)
- **cd:** conferência de despacho do publish via GossnabClient autenticado (ref #73 - ph5)
- binário versionado na entrega da Pratilera (closes #70 - ph9)
- **cd:** chore(cd): changelog do binário versionado da Pratilera (ref #70) (ref #70 - ph8)
- **cd:** test(cd): fronteira do ler-modificar-escrever do índice e mutação dirigida (ref #70) (ref #70 - ph7)
- **cd:** feat(cd): entrega da Pratilera publica binário versionado e índice com revalidação (ref #70) (ref #70 - ph5)
- **cd:** test(cd): contrato do binário versionado e do Cache-Control assinado (ref #70) (ref #70 - ph4)
- **cd:** docs(cd): spec do nome de binário versionado na entrega da Pratilera (ref #70) (ref #70 - ph3)
- **gossnab-client:** notify_deployment no contrato canônico, chamado ao fim da entrega (closes #53)
- notify_deployment no contrato canônico, chamado na entrega (closes #53 - ph9)
- test(gossnab-client): mutantes e fronteiras do notify_deployment (ref #53) (ref #53 - ph7)
- fix(gossnab-client): notify_deployment no contrato canônico, rota /api/v1, token goss_svc_ e chamada ao fim da entrega (ref #53) (ref #53 - ph5)
- test(gossnab-client): contrato do notify_deployment e chamada na entrega (ref #53) (ref #53 - ph4)
- docs(gossnab-client): arquivo da spec-53 (spec permanente do ticket) (ref #53) (ref #53 - ph3)
- docs(gossnab-client): spec do notify_deployment no contrato canônico e chamado na entrega (ref #53) (ref #53 - ph3)
- kn sem saída de fachada: status/sync/publish banca reais (closes #54 - ph9)
- **cli:** status/sync reais via Gossnab e publish banca executando o fluxo (ref #54 - ph5)
- **ci:** publicar kn tambem com versao unica para webhook
- **cascade:** ordenar dependencias gambi com BTreeSet
- **cascade:** consolidar cargo update e barreira de pinamento
- apontar repo.address para pratilera.2lp.in (closes #48 - ph9)
- publicar apk em pratilera/ com versionCode real (closes #46 - ph9)
- adiar purga de staging ao fim do delivery (closes #45 - ph9)
- adiar purga de staging para final do delivery (ref #45 - ph5)
- testar nao purga imediata de site (ref #45 - ph4)
- spec de purga transacional de site.tar.gz (ref #45 - ph3)
- mapear usuario ssh ubuntu para obione e obitwo (closes #44 - ph9)
- resolver usuario ssh ubuntu para obione e obitwo (ref #44 - ph5)
- testar mapeamento de usuario ssh por no (ref #44 - ph4)
- spec de mapeamento de usuario ssh por no (ref #44 - ph3)
- preservar pacotes na forja com purge false (closes #43 - ph9)
- propagar erro de entrega no kn delivery (closes #42 - ph9)
- formatar linha longa no cli (closes #41 - ph9)
- formatar linha longa no cli (ref #41 - ph4)
- especificar formatacao rustfmt no cli (ref #41 - ph3)
- propagar erro de entrega no kn delivery (closes #39 - ph9)
- desacoplar auto-deploy do gossnab via nohup (closes #38 - ph9)
- Workers Static Assets em [sites] e probe SSH (closes #36 - ph9)
- tag estavel so GOST; liberar -dev nos demais (closes #33 - ph9)
- instalar hook antes do cccp check no CI (closes #30 - ph9)

### Refactoring
- gravar apks apenas sob pratilera/ no r2 (closes #47 - ph9)
- purga de elementos obsoletos no kombinat (closes #27 - ph9)
- purgar gostver regras e delivery (closes #26 - ph9)
- **gost:** quality gate e conformidade estrita (ref #26 - ph8)
- **gost:** testes de mutacao de rules e delivery (ref #26 - ph7)
- **gost:** purgar gostver regras e delivery (ref #26 - ph5)
- **gost:** testes de purga de gostver e delivery (ref #26 - ph4)
- **gost:** especificar purga de gostver e delivery (ref #26 - ph3)
- purgar modulos arcaicos de grafo e worker (closes #24 - ph9)
- **cd:** quality gate e conformidade estrita (ref #24 - ph8)
- **cd:** testes de mutacao para purga arcaica (ref #24 - ph7)
- **cd:** purgar modulos arcaicos de grafo e worker (ref #24 - ph5)
- **cd:** especificar purga de modulos arcaicos (ref #24 - ph3)
- purgar manifestos de containerizacao (closes #17 - ph9)
- **docker:** purga de dockerfile e compose (ref #17 - ph5)
- converter kombinat em cli puro (closes #16 - ph9)
- **arch:** purgar daemon e converter em cli (ref #16 - ph5)

### Documentation
- **ci:** contrato de CI no desenho novo: workflow unico no GitHub, publish do kn via releases, .forgejo aposentado (ref #72 - ph3)
- **cd:** contrato: preparo e gates de assinatura de APK na delivery da Pratilera (ref #75 - ph3)
- **cd:** contrato da conferência de despacho autenticada no publish da dev (ref #73 - ph3)
- **cd:** especificar a cascata sem check local, com PR e merge via forja (ref #60 - ph3)
- **cd:** especificar a redistribuicao de artefatos das releases do GitHub (ref #59 - ph3)
- **cd:** especificar o publish da dev sob despacho (ref #58 - ph3)
- **cli:** especificar status/sync/publish banca reais sem fachada (ref #54 - ph3)
- **docker:** documentar execucao cli pura no readme (ref #17 - ph3)
- **arch:** especificar conversao em cli puro (ref #16 - ph3)
- consolidar documentacao viva de cd (closes #9 - ph9)
- adicionar teste para doc viva de cd (ref #9 - ph4)
- consolidar documentacao viva de cd (ref #9 - ph3)
- **gossnab:** especificar integracao gossnab e cd (ref #5 - ph3)

### Testing
- **ci:** teste de contrato no desenho novo: workflow unico no GitHub com publish-kn via releases (red) (ref #72 - ph4)
- **cd:** mutacao no diff: 16 mutantes (4 mortos, 3 inviaveis, 9 sobreviventes nos caminhos reais de ferramenta); testes da classificacao apertados e rerun do subconjunto 4 mortos, 1 inviavel, 0 sobreviventes (ref #75 - ph7)
- **cd:** contrato do preparo e dos gates de assinatura da delivery (vermelho) (ref #75 - ph4)
- **cd:** mutação restrita ao diff: 3 mutantes, 2 mortos, 1 inviável (ref #73 - ph7)
- **cd:** teste vermelho da conferência de despacho autenticada (ref #73 - ph4)
- **cd:** mutantes e fronteiras da cascata com PR (ref #60 - ph7)
- **cd:** testes da cascata com PR do bump e portao na CI (ref #60 - ph4)
- **cd:** mutantes e fronteiras da redistribuicao de artefatos (ref #59 - ph7)
- **cd:** testes da redistribuicao de artefatos das releases do GitHub (ref #59 - ph4)
- **cd:** mutantes e fronteiras do publish da dev (ref #58 - ph7)
- **cd:** testes do publish da dev sob despacho (ref #58 - ph4)
- **cli:** adicionar a suíte anti-fachada que faltou no commit anterior (ref #54 - ph4)
- **cli:** testes anti-fachada para status/sync/publish banca (vermelho) (ref #54 - ph4)
- **docker:** validar mutacoes de readme e manifestos (ref #17 - ph7)
- **docker:** red test de purga de manifestos (ref #17 - ph4)
- **arch:** validar mutacoes de flags legadas (ref #16 - ph7)
- **arch:** red test rejeitando comando daemon (ref #16 - ph4)
- **gossnab:** adicionar testes de mutacao em gossnab (ref #5 - ph7)
- **gossnab:** adicionar teste do cliente gossnab (ref #5 - ph4)

### Maintenance
- **ci:** workflow unico no GitHub com publish-kn via releases do repo; .forgejo/workflows removido (ref #72 - ph5)
- **pratilera:** delivery assina APK sem a assinatura da fábrica, com gates de assinante e de versão canônica (closes #75)' (#76) from feat/75-delivery-assina-apk-sem-a-assinatura-da-fabrica-zipalign-apksigner-com-gates-de-assinante-e-de-versa into main
- **publish:** conferência de despacho do kn publish crate sem autenticação (14 publish-dev falhados)' (#74) from fix/73-conferencia-de-despacho-do-kn-publish-crate-sem-autenticac into main
- **cd:** higiene: formatação do método de conferência no cliente (ref #73 - ph8)
- **cd:** nome de binário versionado na entrega da Pratilera (ref #70)' (#71) from fix/70-nome-de-binario-versionado-na-entrega-nome-esta into main
- **docs:** atualizar snapshot docs/external/gossnab.yaml pro OpenAPI pós-#82' (#68) from chore/snapshot-gossnab-openapi-pos-82 into main
- **docs:** atualizar snapshot docs/external/gossnab.yaml pro OpenAPI pós-#82
- espelho de checks no GitHub Actions e imagens gost-ci via GHCR (closes #65)' (#66) from ci/65-migracao-ci-externa-onda-2-espelho-de-checks-no-github-actions-e-imagens-gost-ci-via-ghcr into main
- espelho de checks no GitHub Actions e imagens gost-ci via GHCR (closes #65 - ph9)
- espelho de checks no GitHub Actions e imagem do publish via GHCR (ref #65)
- teste de contrato do espelho de checks no GitHub (ref #65)
- contrato do espelho de checks no GitHub e imagens via GHCR (ref #65)
- **cd:** fmt, clippy e docs da cascata com PR (ref #60 - ph8)
- **cd:** fmt, clippy e docs da redistribuicao de artefatos (ref #59 - ph8)
- **cd:** fmt, clippy e docs do publish da dev (ref #58 - ph8)
- sincronizar Cargo.lock, .gost e .gitignore (closes #49 - ph9)
- atualizar perfil lilya para 2.2.0 (closes #40 - ph9)
- atualizar perfil lilya para 2.2.0 (ref #40)
- especificar atualizacao para lilya 2.2.0 (ref #40)
- habilitar workflow_dispatch e publicar kn (closes #29 - ph9)
- publicar kn-linux-amd64 nos Generic Packages (closes #28 - ph9)
- alinhar conformidade gost 3.0 e lilya 2.1 (closes #11 - ph9)
- conteinerizar daemon kombinat com compose (closes #6 - ph9)
- conteinerizar daemon kombinat com compose (ref #6 - ph5)
- adicionar testes para docker e compose (ref #6 - ph4)
- especificar padrao de conteinerizacao (ref #6 - ph3)
- **deps:** sincronizar Cargo.lock com versao local
- **init:** initial scaffolding under GOST

## [Unreleased]

### Added
- **cd:** curadoria da Banca pós-Forgejo Actions: o `kn delivery` que publica binário/APK encadeia a curadoria do (app, canal, versão) — payload montado dos pacotes da Gambi, receita declarada da Banca (`banca_pipeline.py`) em checkout e integração por branch + PR + merge via API, com livro-razão de idempotência e falha ruidosa `ERR_CURATION_*`; subcomando `kn curate` para reprocessamento manual (closes #78 - ph9)
- **cd:** delivery de site com Worker a partir do manifesto `ci_ready`: com `manifest_url` no `[sites]` do `delivery.toml`, o `kn delivery` confere o despacho `cd` vivo no Gossnab (app + SHA do manifesto), baixa o bundle da `location` com digest sha256 conferido e publica o Worker completo (módulo + assets) via API da Cloudflare; sem `manifest_url`, segue o caminho do registo genérico (closes #77 - ph9)
- **ci:** espelho de checks no GitHub Actions (`.github/workflows/ci.yml` só com o job de checks equivalente ao canônico, com guarda de `server_url`) e imagem do `publish-nightly` servida pelo GHCR (`ghcr.io/lumenpink/gost-ci-cross:latest`); publish/CD segue exclusivo da Gambi, contrato em `docs/ci-e-espelho-github.md` (closes #65 - ph9)
- **cd:** cascata sem verificação local por compilação: o bump vira branch + PR na forja e mergeia via API só com o verde lido no run; vermelho fica aberto e visível, sem push direto na main (closes #60 - ph9)
- **cd:** `kn redistribute --repo <dono>/<nome> --channel <dev|stable>` — busca artefatos compilados nas releases públicas do GitHub (estável na tag, dev na prerelease rolante) e redistribui pra Banca e pra Pratilera pelos destinos do `delivery.toml`, com idempotência por versão + SHA-256 (closes #59 - ph9)
- **cd:** `kn publish crate --repo <dono>/<nome> --sha <sha>` — publish da dev no registro Cargo da Gambi sob despacho do Gossnab: guarda de despacho vivo, checkout exato do SHA e `cargo publish --no-verify`; sem despacho, sem publish (closes #58 - ph9)

### Fixed
- **cd:** publicação de site com Worker inclui no `metadata.bindings` do PUT a entrada `{name: <declarado>, type: assets}` quando o `wrangler.jsonc` declara `assets.binding` — a Cloudflare não cria `env.ASSETS` a partir do `metadata.assets`, e sem a entrada o Worker publicado ficava com `bindings: []` e rebentava em toda rota de asset (Banca em HTTP 500/1101); o nome do binding sai da declaração, nunca de convenção (closes #86 - ph9)
- **cd:** download do bundle de site da delivery `ci_ready` em streaming pra ficheiro temporário, com SHA-256 calculado sobre o stream — some o teto implícito de 10 MiB do `read_to_vec()` do ureq que abortava bundles reais (o da Banca tem ~47 MiB e a delivery morria antes de qualquer publicação); digest segue conferido antes de extrair e o despacho ganha o caminho por ficheiro `dispatch_site_bundle_file` (closes #84 - ph9)
- **cd:** entrega da Pratilera publica o APK sob nome versionado (`pratilera/<app>-<versao>.apk`, versão canônica verbatim) e o índice referencia esse nome — a chave estável `<app>.apk` não é mais escrita, então o cache da CDN não serve mais o binário anterior sob o índice novo (o Droid-ify recusava a atualização por integridade); binário versionado gravado com `Cache-Control: public, max-age=31536000, immutable` e arquivos do índice com `no-cache, max-age=0, must-revalidate`, com o cabeçalho dentro da assinatura SigV4 (spec-70, #70)
- **gossnab-client:** `notify_deployment` no contrato canônico do Gossnab (struct única de `contracts`, rota `POST /api/v1/events/deployment`, token de escrita `goss_svc_`) e chamado ao fim de cada entrega remota do `kn delivery`, resolvendo os artefatos por `pending-cd` — o Gossnab agora registra a entrega e limpa o pendente; falha ao notificar é erro visível com saída não-zero (closes #53)
- **cli:** `kn status` e `kn sync` reais consultando o Gossnab (sem hardcoded `idle/0`; Gossnab fora gera erro explícito e saída não-zero) e `kn publish banca` executando o fluxo real da Banca (upload R2, SHA-256, manifesto `banca.json`, retenção e purga reportada honestamente), com cada etapa impressa somente após a operação correspondente (closes #54)

### Removed
- **docker:** purgar Dockerfile, compose.yaml e testes legados de containerizacao (closes #17)

### Changed
- **arch:** converter kombinat em executor cli puro e purgar servidor daemon axum (closes #16)

### Added
- **cd:** implementar política de retenção estrita da Banca (5 estáveis / 10 nightlies), purga de staging e rollback automático em falha de probe SSH (closes #15)
- **ingress:** integrar motor híbrido com rotas de webhooks (`/hooks/gambi`, `/hooks/gossnab`) e worker de polling em background para consistência eventual (closes #14)
- **cli:** implementar agente cli `kn` com subcomandos operacionais `daemon`, `status`, `sync`, `deploy`, `dispatch` e `rollback` (closes #13)
- **cli:** incorporar atalho de duas letras `kn` para o Kombinat ao lado de `kombinat` (closes #12)

### Changed
- **ci:** elevar conformidade para gost 3.0 e lilya 2.1 (closes #11)

### Added
- **docker:** conteinerizar daemon kombinat com compose e execucao isolada (closes #6)
- **cd:** implementar continuous deployment de stacks conteinerizadas via ssh (closes #8)
- **cd:** implementar despacho de binarios para banca r2 e pratilera com purga de staging (closes #7)
- **contract:** fixar docs/external/gossnab.yaml e automatizar propagacao em cascata de schemas (closes #10)
- **docs:** consolidar documentacao viva de cd e purgar specs incrementais (closes #9)
- **gossnab:** migrar orquestração de dependências para API viva do Gossnab e implementar purga de staging e notificações de CD (closes #5)
- Registro do pacote `urupema` e cascata downstream para `lauda-server` e `lauda-index` (#4).
- Inicialização do repositório em conformidade com o padrão GOST.
