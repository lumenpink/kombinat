# Arquitetura de Continuous Deployment (CD) e Orquestração — Kombinat

## 1. Visão Geral
O Kombinat assume formalmente a responsabilidade pela Entrega Contínua (CD) do ecossistema, desonerando completamente a esteira de CI da Gambi de qualquer contato com servidores ou storages externos.
Ele opera como um executor especialista CLI sob demanda através do binário completo `kombinat` ou pelo atalho canônico de duas letras `kn`, suportando os subcomandos operacionais: `status`, `sync`, `deploy`, `dispatch` e `rollback`. Toda a orquestração de filas e webhooks é gerenciada pelo Gossnab.

```
┌──────────────┐     1. Invocação    ┌──────────────┐
│   Gossnab    ├────────────────────►│              │
│    (SSOT)    │◄────────────────────┤              │
└──────────────┘     5. Notificação  │              │
                                     │   Kombinat   │
┌──────────────┐     2. Download     │   (kn CLI)   │
│  Gambi CI    ├────────────────────►│              │
│ (Staging pkg)│◄────────────────────┤              │
└──────────────┘     4. Purga DELETE │              │
                                     │              │
┌──────────────┐     3. Upload       │              │
│ Banca / R2   │◄────────────────────┤              │
└──────────────┘                     │              │
                                     │              │
┌──────────────┐     3. SSH Compose  │              │
│  Servidores  │◄────────────────────┘              │
│(obizero/one) │
└──────────────┘
```

## 2. Fluxo Operacional de CD

1. **Invocação Especialista:** O Kombinat opera sob demanda disparado pelo Gossnab ou via CLI:
   - **Disparo pelo Gossnab:** O `gossnabd` recebe webhooks de pacotes e invoca assincronamente `kn dispatch <app> <version>`.
   - **CLI Operacional:** Operadores podem disparar manualmente `kn dispatch`, `kn deploy` ou `kn rollback`.
2. **Download de Staging:** Puxa o artefato efêmero compilado na Gambi (`/api/packages/{owner}/generic/{app}/{version}/{filename}`).
3. **Auditoria Criptográfica:** Valida o hash SHA-256 esperado e assina a release com a chave GPG/minisign canônica.
4. **Despacho Externo:**
   - **Banca (Cloudflare R2):** Publica sob o prefixo `banca-artifacts/{app}/{channel}/` preservando cotas estritas de retenção (5 estáveis, 10 nightlies). Artefatos antigos excedentes são descartados automaticamente.
   - **Pratilera (Repositório F-Droid / APK):** Assina APKs com chaves de produção montadas em `/etc/gossnab/keys`, publica no storage da Pratilera e expurga versões anteriores excedentes.
5. **Purga Imediata de Staging:** Emite `DELETE /api/packages/{owner}/generic/{app}/{version}/{filename}` contra a Gambi para descarte imediato, mantendo o storage da esteira de CI limpo e hermético.
6. **Deploy de Stacks via SSH:** Para serviços com stacks conteinerizadas, executa comandos remotos via SSH nos servidores (`obizero`, `obione`, `obitwo`):
   ```sh
   docker compose -f ~/stacks/<slug>/compose.yaml pull
   docker compose -f ~/stacks/<slug>/compose.yaml up -d
   docker image prune -f
   ```
   A orquestração SSH utiliza chaves herméticas sem senha montadas sob demanda.
7. **Verificação e Rollback:** Monitora a probe de saúde por 15s. Caso falhe, reverte para a tag estável anterior.
8. **Notificação:** Envia `POST /api/v1/events/deployment` para o Gossnab com o relatório de implantação.

## 3. Postura de Segurança e Isolamento
O Kombinat opera confinado na rede privada (nó de orquestração). Ele não expõe portas públicas na internet, comunicando-se estritamente no sentido de saída (*egress* unidirecional).

## 4. Governança de Contratos Externos e Cascata de Schemas
O Kombinat consome as APIs do Gossnab e da forja Gambi/Forgejo. Os contratos OpenAPI de cada serviço residem estaticamente em `docs/external/<provider>.yaml`.
Quando o Gossnab publica nova especificação, o motor de cascata do Kombinat atualiza os snapshots em `docs/external/` nos repositórios downstream e dispara a suíte de validação fail-fast (`serde(deny_unknown_fields)`).

## 5. Especificação de Publicação de APKs (Pratilera)

### 5.1 Pipeline de Assinatura e Publicação
Para pacotes móveis Android, o Kombinat executa o fluxo (ticket #75, desenho de 2026-12-20 — a CI roda no GitHub e em casa é só delivery):
1. **Inspeção do assinante:** Leitura do certificado do APK recebido (`apksigner verify --print-certs`) e classificação: **fábrica** (SHA-256 do assinante = `7beec8b0a6c7946b04d538543d495a8210ad6cfc1859f42e7180bcfbd38fe582`, a constante única do módulo, a mesma gravada como `signer` no índice), **descartável** (sem assinatura ou DN `CN=Android Debug` — a saída dos builds do GitHub) ou **desconhecido** (qualquer outro assinante).
2. **Preparo:** APK da fábrica passa **sem re-assinar** (idempotente — bytes e hash preservados). APK descartável é **zipalinhado e assinado** (`zipalign` + `apksigner sign`, esquema v2/v3) com a keystore protegida `/etc/gossnab/keys/in_twolp_release.keystore` (ou `PRATILERA_KEYSTORE_PATH`), alias `in_twolp` — a mesma que assina o `index-v1.jar`. APK de assinante **desconhecido é recusado** com `ERR_APK_SIGNER_REFUSED`: nunca é publicado nem re-assinado por cima.
3. **Gates pré-publicação:** Antes de qualquer upload, o artefato final é re-inspecionado: assinante = fábrica; `versionName` lido do APK (aapt2) = versão canônica derivada da versão da entrega (a versão do pacote sem o sufixo nightly `-dev.<data>.<hash>` da CI); `versionCode` lido do APK = derivação canônica da versão (contador `dev.NN`; sem contador, `major*10000+minor*100+patch`). Divergiu, a delivery falha e **nada sobe**. A entrada do índice grava o **versionName lido do APK**, não a versão do pacote verbatim. Em modo real, ferramenta ausente pra um gate (`apksigner`, `zipalign`, `aapt2`) é erro ruidoso `ERR_*` — gate nunca é pulado em silêncio; o modo simulado/hermético (`KOMBINAT_SIMULATED_SIGNING`) vale só pra testes e CI sem as ferramentas.
4. **Despacho para Pratilera:** Upload do APK assinado pro R2 (`pratilera/<app>.apk`), atualização do `index-v1.json` e do `index-v1.jar` assinado.
5. **Política de Retenção Estrita:** Manter no máximo 5 versões estáveis ou 10 nightlies por aplicativo. Versões mais antigas são removidas do disco e do índice.

### 5.2 Árvore de Decisão Técnica (Natasha)
- **Por que assinar no Kombinat e não na CI?**
  Para a chave privada de release do Android nunca sair de casa. Desde 2026-12-20 a CI roda no GitHub (checks e builds) e em casa é só delivery: o build sai de lá **sem assinatura de release** — no caso do mocambo, com a assinatura descartável `debug` do AGP (mocambo#103) — e quem assina é o Kombinat, que opera isolado com acesso exclusivo ao volume seguro `/etc/gossnab/keys`.
- **Alternativa descartada:** Subir a keystore pros Actions secrets do GitHub. Recusada na decisão de 2026-12-20: um vazamento do segredo atingiria todos os apps da loja, que compartilham o mesmo assinante.
- **Por que não re-assinar quem já chega assinado pela fábrica?**
  Idempotência e integridade: o APK que já carrega o assinante da fábrica é publicado byte a byte, com o hash que a origem produziu; re-assinar trocaria o artefato sem necessidade.
- **Por que recusar assinante desconhecido em vez de assinar por cima?**
  Assinante que não é a fábrica nem o descartável esperado do pipeline é origem não comprovada; assinar por cima lavaria a procedência. A recusa é ruidosa e nomeia o DN/digest encontrado.
- **Alternativa descartada:** Fazer o signing em serviço separado HTTP. Descartado para manter a simplicidade do modelo Unix CLI sob demanda sem daemons adicionais.

## 6. Especificação da Banca (Cloudflare R2) e Manifesto Central

### 6.1 Arquitetura de Distribuição e R2
A Banca distribui binários universais através do Cloudflare R2:
1. **Configuração S3/R2:** Credenciais injetadas via `R2_ENDPOINT` (ou `R2_ACCOUNT_ID`), `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY` e `R2_BUCKET_NAME`.
2. **Layout de Objetos:**
   - Binários: `banca-artifacts/{app}/{channel}/{filename}`
   - Manifesto: `banca-artifacts/banca.json`
3. **Manifesto `banca.json`:** Contém catálogo indexado por aplicativo e canal com `app`, `version`, `channel`, `platform`, `url`, `sha256`, `size_bytes` e `published_at`.
4. **Retenção Estrita:** Ao publicar novo binário, o Kombinat calcula as cotas (máximo 5 estáveis / 10 nightlies), purga objetos excedentes no R2 e atualiza o manifesto.
5. **Purga em Staging (Gambi):** Emite `DELETE /api/packages/{owner}/generic/{app}/{version}/{filename}` na forja após validação do upload no R2.

### 6.2 Árvore de Decisão Técnica (Natasha)
- **Por que Cloudflare R2 para a Banca?** Zero custo de tráfego de saída (*egress free*) e alta performance de distribuição global via CDN.
- **Por que purga imediata na Gambi?** O servidor da forja possui armazenamento local finito; runners de CI usam o registry de pacotes apenas como staging efêmero de trânsito.

## 7. Especificação de Artefatos Genéricos no Cloudflare R2

### 7.1 Layout e Regras de Publicação
Para pacotes de código-fonte, tarballs, SBOMs e assets avulsos:
1. **Subcomando:** `kn publish artifact <arquivo> --app <app> --version <semver> [--channel <channel>] [--target-prefix <prefix>]`.
2. **Chave Canônica:** `{target_prefix}/{app}/{version}/{filename}` (prefixo padrão: `artifacts`).
3. **Imutabilidade Estrita em Release Estável:** Caso o canal seja `stable`, proíbe sobrescrita sem flag explícita `--force` para resguardar a integridade histórica.
4. **Auditoria de Integridade:** Gera relatório contendo SHA-256, tamanho em bytes e URL canônica.

### 7.2 Árvore de Decisão Técnica (Natasha)
- **Por que separar da Banca?** A Banca é estritamente indexada para executáveis binários via `banca.json`. Misturar SBOMs, assinaturas avulsas e tarballs quebraria os clientes leves que consultam a Banca.
- **Alternativa descartada:** Subir artefatos no GitHub Releases. Descartado para manter autonomia e controle direto sobre nossa infraestrutura de distribuição.

## 8. Especificação de Publicação de Sites Estáticos (Cloudflare Pages)

### 8.1 Direct Upload via API REST
Para documentações compiladas (GOST specs, mdBook), manuais técnicos e landing pages:
1. **Subcomando:** `kn publish site <app> <dir> [--branch <branch>] [--commit-hash <hash>]`.
2. **Varredura Recursiva:** Coleta todos os arquivos estáticos, calcula hashes individuais e tamanho agregado do bundle.
3. **Despacho Direto via API REST:** Envia diretamente para `https://api.cloudflare.com/client/v4/accounts/{account_id}/pages/projects/{project_name}/deployments` usando `CLOUDFLARE_API_TOKEN`.
4. **Relatório de Implantação:** Retorna o ID da implantação, total de arquivos despachados e URL canônica/preview (`https://{project}.pages.dev`).

### 8.2 Árvore de Decisão Técnica (Natasha)
- **Por que Direct Upload via API nativa e não Wrangler CLI?** O Wrangler exige runtime Node.js e gerenciador npm no contêiner. O Kombinat utiliza chamadas HTTP nativas leves (`ureq`), mantendo a imagem de produção enxuta, rápida e sem dependências pesadas de runtime externo.
- **Alternativa descartada:** Servir sites estáticos a partir de bucket cru S3/R2. Descartado porque o Cloudflare Pages fornece compressão automática, cache inteligente na borda, headers SPA e deploy previews atômicos.

## 9. Especificação de Deploy Remoto via SSH e Rollback

### 9.1 Ciclo de Implantação e Health Probe
Para nós de infraestrutura remota gerenciados via SSH (`obizero`, `obione`, `obitwo`):
1. **Credenciais Herméticas:** Conexões SSH autenticadas por chave Ed25519 montada em `/etc/gossnab/keys/deploy_key` ou configurada via `SSH_KEY_PATH`.
2. **Ciclo de Atualização:**
   - `pull`: Atualiza imagens conteinerizadas da stack.
   - `up`: Reinicia serviços com a nova tag de imagem.
   - `prune`: Remove imagens não referenciadas para manter os discos dos nós limpos.
3. **Probe de Saúde:** Sonda endpoint `/healthz` da aplicação por até 15s.
4. **Rollback Automático:** Caso a probe retorne erro HTTP ou timeout, executa imediatamente a restauração da tag anterior e registra a falha.

### 9.2 Árvore de Decisão Técnica (Natasha)
- **Por que SSH direto e não agentes como Nomad, Kubernetes ou Portainer?**
  Nossa infraestrutura roda nós dedicados enxutos. Execução remota SSH com Docker Compose evita overhead computacional de control-planes pesados e mantém a rastreabilidade total no log do Kombinat.
- **Alternativa descartada:** Usar Docker Swarm ou Kubernetes. Descartado para manter a simplicidade operacional, consumo mínimo de memória e robustez em servidores bare-metal modestos.

## 10. Manifesto Declarativo de Entrega (.gost/delivery.toml)

### 10.1 Convenção sobre Configuração e Presença Ativa
Para garantir autonomia total a cada repositório e eliminar acoplamento rígido de nomenclatura:
1. **Presença Ativa:** Não há campos `enabled = true/false`. A simples presença de uma seção (`[binaries]`, `[artifacts]`, `[mobile]`, `[sites]`, `[services]`) no `.gost/delivery.toml` ativa a respectiva entrega. Ausência da seção significa que o projeto não realiza aquela publicação.
2. **Defaults da Kollontai:**
   - `name`: Herda o identificador base do repositório/projeto.
   - `retention`: Herda 5 estáveis / 10 nightlies.
   - `dir` em `[sites]`: Herda `site/`.
   - `target`: Assume os destinos padrão do ecossistema (`banca`, `pratilera`, `cloudflare-r2`, `cloudflare-pages`), aceitando alvos customizados.
3. **Subcomando Operacional:**
   `kn delivery [DIR] [--channel <c>] [--version <v>]`
   Lê `.gost/delivery.toml` do repositório indicado e executa sequencialmente todas as entregas ativas.

### 10.2 Árvore de Decisão Técnica (Natasha)
- **Por que nomes agnósticos (`binaries`, `mobile`, `sites`)?** Evita amarrar a especificação pública a nomes internos da fábrica (`banca`, `pratilera`), permitindo distribuição em outros repositórios/lojas (GitHub, F-Droid, NeoCities).
- **Por que presença ativa sem boilerplate?** Evita dezenas de linhas desnecessárias de `enabled = false` em projetos que publicam apenas um tipo de artefato.

## 11. Purga de Módulos Arcaicos e Confinamento Hermético

### 11.1 Desacoplamento de Grafo e Workspace
Os módulos arcaicos `graph.rs` e `worker.rs` foram purgados:
1. **Grafo de Dependências e Cascade:** Centralizado no `gossnab` (`gossnab cascade`), que analisa árvores de dependência e dispara novos builds na forja. O Kombinat não resolve nem despacha bumps em outros repositórios.
2. **Confinamento do Host:** O Kombinat não realiza auditoria de workspace nem clones locais no host (`worker.rs`). Opera exclusivamente confinado com acesso a `/data` e `/etc/gossnab/keys`, recebendo artefatos do Generic Package Registry da Gambi.

### 11.2 Árvore de Decisão Técnica (Natasha)
- **Por que purgar e não manter deprecado?** Elimina dívida técnica, previne que código novo use o Kombinat para alterar o workspace do desenvolvedor e mantém a base de código 100% alinhada à sua função primária: entrega contínua.
- **Resolução do Ticket #24:** Módulos `graph.rs`, `worker.rs` e seus respectivos testes purgados com sucesso, com validação de hermeticidade em `tests/hermetic_spec.rs`.

## 12. Consumo de Staging Efêmero e Desempacotamento de Sites Estáticos

### 12.1 Fluxo de Ingestão e Despacho de Sites
No fluxo de Continuous Deployment para sites estáticos e documentação:
1. **Download do Pacote de Staging:** O Kombinat obtém o artefato compilado (`site.tar.gz`) do Generic Package Registry da Gambi via requisição autenticada:
   `GET /api/packages/{owner}/generic/{app}/{version}/{filename}`
2. **Desempacotamento em Diretório Efêmero:** O arquivo compactado em gzip/tarball é extraído de forma segura e atômica sob `/data/tmp/{app}/site`.
3. **Publicação via Direct Upload:** O diretório desempacotado é enviado para a API REST do Cloudflare Pages (`publish_pages_site`).
4. **Purga do Registry e Limpeza Local:** O artefato de staging é deletado da Gambi via `DELETE` e o diretório temporário local é removido do disco.

### 12.2 Árvore de Decisão Técnica (Natasha)
- **Por que tarball `site.tar.gz` para sites estáticos?** O Generic Package Registry de forjas Git (Forgejo/Gitea/GitHub) armazena arquivos individuais ou blobs versionados. Compactar o diretório de build em um único `.tar.gz` padroniza o artefato de staging e minimiza transferências de centenas de arquivos pequenos pela rede.
- **Por que desempacotar no Kombinat e não mandar o tar direto ao Cloudflare Pages?** A API Direct Upload do Cloudflare Pages opera indexando hashes individuais de arquivos (`{ "/index.html": "<sha1_hash>" }`) e enviando formulários multipart individuais por hash inexistente. O Kombinat, portanto, precisa ter os arquivos descompactados para calcular esses hashes e fazer o upload direto.
- **Resolução do Ticket #25:** Módulo `src/cd/staging.rs` implementado com download autenticado via `StagingPackageDownloader`, desempacotamento seguro via `unpack_site_tarball` e orquestração atômica em `dispatch_staged_site`. Validado em `tests/staging_spec.rs`.

## 13. Adequação Normativa GOST v3.0, Purga do GOSTVER e Manifesto Delivery

### 13.1 Confinamento Estrito em .gost/
Na Metanorma GOST v3.0:
1. O arquivo plano `GOSTVER` na raiz é formalmente purgado por ser um artefato legado da v1/v2. Toda a especificação e autoridade residem em `.gost/GOST.md`.
2. As regras de conformidade são unificadas em `.gost/rules.toml` compiladas em cascata (Kollontai 2.1.0 + Lilya 2.1.0), avaliando 24 checks declarativos.
3. O Kombinat declara suas metas de Continuous Deployment através do manifesto `.gost/delivery.toml` com presença ativa para distribuição na Banca R2.

### 13.2 Árvore de Decisão Técnica (Natasha)
- **Por que purgar GOSTVER no Kombinat agora?** Para alinhar a raiz ao padrão hermético moderno já adotado no CCCP e no Gossnab, evitando divergências na auditoria automatizada do ecossistema.
- **Resolução do Ticket #26:** Arquivo `GOSTVER` purgado da raiz, regras compiladas em `.gost/rules.toml` (24 checks ativos aprovados com 100%) e manifesto `.gost/delivery.toml` criado. Validado em `tests/hermetic_spec.rs`.

## 14. Status, Sync e Publish Banca sem Saída de Fachada (Ticket #54)

### 14.1 Regra geral
Nenhum comando do `kn` imprime linha de sucesso de uma etapa que não executou. O stdout do Kombinat é capturado pelo Gossnab e gravado como log oficial do dispatch: sucesso falso no stdout vira registro falso. Etapa só é anunciada **depois** de concluída; etapa que falha interrompe o comando com erro explícito e saída não-zero.

### 14.2 `kn status` e `kn sync` consultam o Gossnab de verdade
1. **Fonte:** `GossnabClient` contra a URL resolvida por `--gossnab-url`, `GOSSNAB_URL`/`GOSSNAB_SERVER` ou o padrão `https://gossnab.2lp.in`.
2. **`kn status`** lê `GET /api/v1/artifacts/pending-cd` e reporta exatamente o que voltou (contagem e lista `app @ version (canal)`), em texto ou `--json`. Nada de contagem fixa nem de servidores "conectados" presumidos.
3. **`kn sync`** dispara a reconciliação real no Gossnab (`POST /api/v1/convergence/reconcile`), reporta `packages_scanned`, `dispatches_enqueued` e `errors` retornados, e em seguida lê os pendentes reais. A linha de conclusão só sai com os números reais.
4. **Gossnab indisponível:** erro explícito nomeando a URL e saída não-zero — pausa visível, coerente com a postura do ticket #52 (sem despacho e sem fingir sincronia quando o Gossnab está fora).

### 14.3 `kn publish banca` executa o fluxo real da Banca
Orquestração em `publish_binary_to_banca` (`src/cd/banca.rs`), com o armazenamento atrás da porta `BancaStore` (produção: R2 via SigV4 em `src/cd/r2.rs`; testes: fake em memória):
1. Lê o arquivo local e calcula o SHA-256 real.
2. Upload do objeto para a chave canônica `build_banca_object_key(app, canal, arquivo)` — etapa `[2/4]` só é impressa após o `PUT` confirmado.
3. Lê o manifesto `banca-artifacts/banca.json` do bucket (ou cria um vazio), faz `upsert` da entrada (versão, plataforma, URL, SHA-256, tamanho, data), aplica a retenção do canal (`max_stable`/`max_nightly`) deletando os objetos excedentes e regrava o manifesto — etapa `[3/4]` só após a gravação.
4. Purga na Gambi (`purge_gambi_staging`) somente quando pedida (`--purge-gambi`) **e** houver token (`GAMBI_2LP_IN_TOKEN`/`GAMBI_TOKEN`/`FORGEJO_TOKEN`): sem token, a purga é reportada como **pulada**, nunca como `OK` — etapa `[4/4]`.
5. Cada etapa concluída é sinalizada por callback (`BancaStep`) no momento em que termina; é esse callback que imprime no CLI. Se o upload falhar, nenhum evento posterior existe e o comando sai não-zero sem nenhuma linha de OK das etapas seguintes.

### 14.4 Árvore de Decisão Técnica (Natasha)
- **Por que a porta `BancaStore` e não chamar o R2 direto no CLI?** Para o aceite ser executável sem rede nem credenciais: a mesma orquestração roda contra o R2 real e contra um fake em memória que registra as operações, provando que cada linha de OK corresponde a uma operação de verdade (fakes em memória em vez de mocks pesados, GOST-27).
- **Por que o `sync` dispara a reconciliação no Gossnab e não reconcilia localmente?** A reconciliação compara pacotes da forja com o histórico de dispatches, que é estado do Gossnab (SSOT). Reconciliar no `kn` duplicaria a fonte da verdade.
- **Alternativa descartada:** manter `status`/`sync` locais "informativos" com números estimados. Descartado: estimativa impressa como fato foi a causa deste ticket.
- **Resolução do Ticket #54:** `status`/`sync` reais via `GossnabClient` (+ `trigger_reconcile`), `publish banca` executando `publish_binary_to_banca` com eventos por etapa, e testes de regressão com fakes de Gossnab e de storage em `tests/no_facade_spec.rs`.

## 15. Publish da Dev sob Despacho do Gossnab (Ticket #58)

### 15.1 Contrato e Fluxo
1. **Subcomando:** `kn publish crate --repo <dono>/<nome> --sha <sha40> [--forge <url>] [--gossnab-url <url>]` — exatamente os argumentos que o despacho do gossnab#94 emite.
2. **Guarda de despacho:** antes de qualquer efeito, o Kombinat consulta `GET <gossnab>/api/v1/dispatches?app=<nome>&kind=publish-dev` e só prossegue com um despacho vivo (`pending`/`running`) de `version` igual ao SHA pedido. Sem despacho correspondente — ou com o Gossnab inalcançável — recusa com `ERR_CRATE_PUBLISH_NO_DISPATCH` (fail-closed): sem despacho, sem publish. A consulta é **autenticada**: passa pelo `GossnabClient` com o token de serviço (`GOSSNAB_TOKEN`, esquema Bearer), o mesmo cliente das demais chamadas ao Gossnab (correção do ticket #73 — sem autenticação, a resposta é a página HTML do Authelia e a conferência aborta com erro de parse, nunca com a lista de despachos).
3. **Mapeamento host→dono na URL de clone (Ticket #93):** o `--repo` vindo do Gossnab carrega o `full_name` do webhook do GitHub (`lumenpink/<nome>`). Ao montar a URL em `build_clone_url` (`src/cd/crate_publish.rs`), o dono é resolvido pelo host da forja (`resolve_forge_owner`): em `gambi.2lp.in`, o dono é sempre `lumen` (nunca `lumenpink`); em `github.com`, o dono é sempre `lumenpink` (nunca `lumen`); em outros hosts (como endpoints locais de teste), preserva-se o dono informado.
4. **Higiene de credenciais em erros de clone (Ticket #93):** qualquer URL com credencial embutida (`https://usuario:token@host/...` ou `https://token@host/...`) que apareça nos argumentos ou no `stderr` de comandos `git` em `crate_publish` é sanitizada (`sanitize_url_credentials` → `https://***@host/...`) antes de compor erros ou logs, garantindo que nenhum token chegue ao log de despacho do Gossnab.
5. **Checkout exato:** clone completo do repo na Gambi, `git checkout <sha>` e conferência `git rev-parse HEAD == <sha>`. SHA inexistente ou divergente falha sem publicar nada.
6. **Publish sem reteste:** `cargo publish --no-verify --registry gambi` na raiz do checkout. O `--no-verify` é seguro porque os checks verdes do GitHub aprovaram aquele SHA; o Kombinat publica o SHA testado, não outro.

### 15.2 Árvore de Decisão Técnica (Natasha)
- **Por que consultar o despacho em vez de confiar no chamador?** Para invocação manual ou agendada não virar publish sem checks verdes; a consulta é barata e a API já existia.
- **Alternativa descartada:** clone raso da branch padrão. O SHA despachado pode não ser a ponta da branch; clone completo garante o objeto.
- **Resolução do Ticket #58:** módulo `src/cd/crate_publish.rs` com guarda, checkout e publish atrás de executor injetável; testes em `tests/crate_publish_spec.rs` com repo local de verdade e executor falso que observa o `HEAD` no instante do publish.
- **Por que a conferência de despacho passa pelo `GossnabClient` autenticado (Ticket #73)?** A implementação original buscava os despachos com um GET cru, sem token: atrás do Authelia, a resposta era HTML e os 14 primeiros despachos `publish-dev` de produção morreram todos com "Resposta inválida do Gossnab ao conferir despacho". *Alternativa descartada:* tratar a resposta HTML como "sem despacho" — esconderia a causa e manteria o fail silencioso; o erro nomeado continua existindo para resposta inválida, mas o caminho normal agora é o cliente autenticado, e nenhum caminho de conferência sem autenticação resta no fluxo de publish.
- **Por que resolver `host → dono` no `build_clone_url` do `kn` em vez de trocar `--repo` no `gossnabd` (Ticket #93)?** O `--repo` do despacho vem do evento do GitHub (`lumenpink/<nome>`), que é o nome canônico no GitHub e já faz parte do contrato `kn publish crate --repo <dono>/<nome>` (gossnab#94 ↔ kombinat#58). Resolver o dono pelo host da forja dentro de `build_clone_url` corrige tanto `kn publish crate` quanto qualquer outro chamador da Gambi sem quebrar o contrato de despacho nem acoplar o `gossnabd` ao dono interno da Gambi. *Alternativa descartada:* traduzir `lumenpink/` para `lumen/` só no `cli.rs` ou só na string de `--repo` — deixaria `github.com` desprotegido no sentido inverso e exigiria mudança casada no Gossnab.
- **Por que sanitizar URLs no `git()` de `crate_publish` com `https://***@host`?** Quando o `git clone` falha, o erro formatado incluía `args` inteiros com `clone_url` em claro (`https://dono:token@host/...`), vazando a credencial pro `stderr` e pro log persistido do despacho no Gossnab. Substituir toda a porção `userinfo@` da autoridade por `***@` cobre tanto `usuario:token@` quanto `token@` sem mascarar emails fora de URLs HTTP(S).

## 16. Redistribuição de Artefatos das Releases do GitHub (Ticket #59)

### 16.1 Contrato e Fluxo
1. **Comando:** `kn redistribute --repo <dono>/<nome> --channel <dev|stable> [--version <v>] [--dir <projeto>] [--ledger <arquivo>] [--pratilera-dir <dir>]`.
2. **Fonte:** releases públicas do GitHub, sem autenticação (formato canônico do perfil Kollontai §5.5) — estável é a release da tag `v<versão>`; dev é a prerelease rolante de tag `dev`.
3. **Destinos pelo `delivery.toml`:** `.apk` → Pratilera (`publish_apk`, regenerando o `packages.json`) quando há `[mobile]`; artefato com plataforma declarada em `[binaries].platforms` → Banca (`publish_binary_to_banca`, canal `stable`/`nightly`). Versão: no estável, a da tag; no dev, extraída do nome canônico do artefato.
4. **Idempotência:** livro-razão JSON (`<dir>/.kombinat-delivered.json` por padrão) por (app, versão, SHA-256 do artefato) — reprocessar não duplica entrega; mesma versão com bytes novos é artefato novo e é entregue.

### 16.2 Árvore de Decisão Técnica (Natasha)
- **Por que livro-razão próprio e não só a idempotência dos destinos?** O critério é por versão **+ SHA**: a Banca faz upsert por app/versão e aceitaria o reenvio silenciosamente; o livro torna a não-duplicação observável e cobre a Pratilera com a mesma regra.
- **Alternativa descartada:** frente nova dentro do `kn delivery`. A fonte GitHub é externa e por repo/canal; o `delivery` opera o staging local da Gambi. Os destinos, sim, são os mesmos e são reusados pelas funções existentes.
- **Resolução do Ticket #59:** módulo `src/cd/github_artifacts.rs` (parse/seleção/plano puros, executor com fetcher e destinos injetáveis); testes em `tests/github_artifacts_spec.rs`.

## 17. Cascata sem Verificação Local: o Portão é a CI do PR (Ticket #60)

### 17.1 Fluxo novo do bump
1. **Sem compilação local de verificação:** o caminho do bump (Cargo e GOST) não roda nenhuma pré-validação por compilação — o `cargo update` permanece porque produz o `Cargo.lock` que o PR carrega, e ele não compila nada.
2. **Branch + PR:** o bump é commitado na branch `cascade/bump-<pacote>-<versão>`, empurrada pra forja, e vira um PR contra a `main` aberto via API (reexecução reusa o PR aberto da mesma branch). Push direto na main não existe mais no caminho — merge é ato exclusivo da forja.
3. **Verde lido no run:** o Kombinat acompanha o status combinado do commit do PR (`GET /commits/{sha}/status`) com orçamento de espera (`KOMBINAT_CASCADE_CI_ATTEMPTS`, padrão 40; `KOMBINAT_CASCADE_CI_INTERVAL_SECS`, padrão 30) e só então dispara o merge via API, relendo o PR para confirmar — o estado da forja é a verdade.
4. **Vermelho visível:** CI vermelha não mergeia, não retenta em loop e o resultado é reportado com o PR e os contextos/URLs do run; o PR fica aberto na forja para correção. Espera esgotada sem veredito também é reportada, com o PR aberto.

### 17.2 Árvore de Decisão Técnica (Natasha)
- **Por que o portão mudou de lugar em vez de somar os dois?** A verificação local era a versão fraca (só compilação) do que a CI do PR faz completo (fmt, clippy, suíte); manter os dois pagava a compilação duas vezes pelo sinal pior e mantinha compilação de rotina nos obis.
- **Alternativa descartada:** remover só a verificação e manter o push na main. Sem PR não há onde o portão morar, e o push direto seguiria ferindo o merge exclusivo da forja.
- **Resolução do Ticket #60:** porta `BumpForge` em `src/cd/cascade.rs` (produção `ForgejoBumpForge`), `BumpOutcome` tipado nos dois caminhos da cascata e regressão de fonte garantindo a ausência da verificação local e do push na main; testes em `tests/cascade_pr_spec.rs`.

## 18. Notificação de Deployment ao Gossnab: Contrato Único, Chamada Real (Ticket #53)

### 18.1 Contrato e fluxo
1. **Uma struct só:** o evento de deployment é `contracts::gossnab::DeploymentEvent` (`artifact_id`, `app`, `version`, `channel`, `status`, `staging_purged`, `nodes_updated`, com `deny_unknown_fields`), idêntica ao snapshot `docs/external/gossnab.yaml` e ao OpenAPI do Gossnab (par: lumen/gossnab#82). A struct divergente que vivia em `src/gossnab.rs` (com `target_hosts`) foi removida.
2. **Rota real:** `POST {base}/api/v1/events/deployment`. Com token de escrita configurado (env `GOSSNAB_TOKEN`), vai o header `Authorization` (esquema Bearer, token com prefixo `goss_svc_`) — é o que o proxy do obizero (lumen/tulipa-infra#142) exige para a rota passar sem sessão interativa.
3. **Chamada ao fim da entrega remota:** no `kn delivery --app …` (o fluxo que o Gossnab despacha), concluídas as frentes e a purga de staging, o Kombinat resolve os artefatos pendentes (`GET /api/v1/artifacts/pending-cd`), casa por app+versão+canal e emite um evento por artefato, com `staging_purged` e `nodes_updated` reais da execução. É o handler desse evento, no Gossnab, que remove o artefato de `pending-cd` e registra o deployment.
4. **Falha nunca é silêncio:** Gossnab fora, 4xx/5xx ou nenhum artefato casando imprime `✗ Falha ao notificar o Gossnab…` com a causa e o `kn` sai com código não-zero — a entrega já feita não é revertida, mas também não é declarada concluída na SSOT sem o evento.

### 18.2 Árvore de Decisão Técnica (Natasha)
- **Por que resolver o `artifact_id` por `pending-cd` em vez de recebê-lo do despacho?** O despacho do Gossnab chama `kn delivery --app/--channel/--version`, sem id; mudar isso é contrato de outro repo. A leitura de pendentes já existe no cliente e casa todos os artefatos da entrega.
- **Alternativa descartada:** avisar da falha e sair com código 0. O Gossnab marcaria o despacho como sucesso com o artefato ainda pendente na SSOT dele — a divergência que o ticket existe para eliminar. Com código não-zero, a reconciliação do Gossnab reexecuta e a notificação se completa.
- **Resolução do Ticket #53:** `notify_deployment` corrigido e `notify_delivery_completed` em `src/cd/dispatch.rs`, chamado pelo `Commands::Delivery`; testes em `tests/deployment_notify_spec.rs`. Spec completa em `docs/specs/spec-53-notify-deployment-contrato.md`.

## 19. Nome de Binário Versionado na Entrega da Pratilera (Ticket #70)

### 19.1 Contrato e fluxo
1. **Nome versionado:** a entrega `[mobile]` publica o APK assinado sob `pratilera/<app>-<versao>.apk`, com a versão canônica verbatim (`pratilera_apk_filename`/`pratilera_r2_apk_keys` em `src/cd/pratilera.rs`), e o `apkName` do `index-v1.json` referencia esse nome. Cada versão é uma URL nova.
2. **Chave estável aposentada:** `pratilera/<app>.apk` não é mais escrita pela entrega. O resolvedor de "latest" é o índice; links diretos pro binário deixam de ser contrato — superfícies (ex.: vitrine da Banca) apontam pro índice ou pra página do app.
3. **Cache-Control na gravação:** o binário versionado é gravado com `Cache-Control: public, max-age=31536000, immutable` (URL única, conteúdo imutável); `index-v1.json` e `index-v1.jar` — nomes estáveis por protocolo F-Droid — com `no-cache, max-age=0, must-revalidate`, para json e jar não chegarem ao cliente de gerações mistas do cache. O cabeçalho entra como header assinado na SigV4 (`sign_r2_request` com parâmetro opcional; `r2_put_object_with_cache_control` em `src/cd/r2.rs`).
4. **Retenção delegada:** cada publicação órfã a versão anterior no bucket; a política de retenção e a remoção (inclusive dos objetos estáveis antigos) são da operação do ticket #69, não da entrega.

### 19.2 Árvore de Decisão Técnica (Natasha)
- **Por que o nome resolve, e não só o Cache-Control?** O defeito era a URL estável: com a URL igual, a CDN servia o binário anterior (max-age 14400) sob o índice que já declarava o hash novo, e o Droid-ify recusava a atualização por integridade (Lauda dev.316, 2026-12-19 e 2026-12-20). URL nova por versão elimina a classe inteira do problema.
- **Alternativa descartada:** `versionCode` no nome do arquivo. A versão canônica já é única por publicação (gost#87); o código seria redundante e o nome deixaria de ser a identidade legível do artefato.
- **Alternativa descartada:** versionar também o nome do índice. O protocolo F-Droid busca o índice em endereço fixo derivado do `repo.address`; a metade do índice se resolve com revalidação forçada na gravação.
- **Resolução do Ticket #70:** `deliver_mobile_from_gambi` publica e referencia o nome versionado; testes em `tests/pratilera_r2_spec.rs` e `tests/r2_and_pages_spec.rs`. Spec completa em `docs/specs/spec-70-pratilera-binario-versionado.md`.

## 20. Delivery de Site com Worker a partir do Manifesto `ci_ready` (Ticket #77)

### 20.1 Contrato e Fluxo

1. **Ativação declarada:** a frente `[sites]` do `.gost/delivery.toml` declara `manifest_url` (URL padronizada do manifesto `ci_ready` publicado pela CI do repo, padrão `latest` do gossnab#112). Sem `manifest_url`, a frente segue no caminho antigo (bundle `site.tar.gz` do registo genérico da Gambi) — os dois caminhos coexistem por declaração, sem fallback silencioso entre eles.
2. **Guarda de despacho:** antes de baixar qualquer byte, o Kombinat consulta o despacho vivo no Gossnab (`GET /api/v1/dispatches?app=<app>&kind=cd`, autenticado pelo `GossnabClient` com `GOSSNAB_TOKEN`) e confere o manifesto publicado: só prossegue com um despacho `cd` vivo (`pending`/`running`) cuja `version` é o SHA declarado no manifesto. Sem despacho correspondente — ou com o Gossnab inalcançável — recusa com `ERR_SITE_DELIVERY_NO_DISPATCH` (fail-closed): sem despacho, sem delivery. É a mesma guarda do `kn publish crate` (§15), aplicada ao par (app, SHA do manifesto).
3. **Bundle fechado:** do manifesto sai o artefato de `type = "site"` (`location` https + `digest` `sha256:<hex>`). O Kombinat baixa o bundle da `location` em streaming pra ficheiro temporário (§22) e confere o SHA-256 calculado sobre o stream antes de extrair: divergiu, `ERR_SITE_BUNDLE_DIGEST_MISMATCH` e nada publica. Manifesto sem artefato `site`, com digest fora da forma ou com SHA inválido recusa com `ERR_SITE_MANIFEST_*` nomeado.
4. **Layout do bundle:** raiz com a árvore de assets em `site/`, o módulo do Worker e o `wrangler.jsonc` (na Banca: `src/worker.js` + `wrangler.jsonc`). Site sem módulo declarado segue como site estático puro pelo caminho de assets existente.
5. **Publicação do Worker completo:** com módulo, a publicação monta o PUT em `/workers/scripts/{nome}` com **duas** partes: o `metadata` (jwt da sessão de assets + `compatibility_date`/`compatibility_flags` derivados do `wrangler.jsonc` + bindings derivados) e a parte do módulo principal (nome do ficheiro de `main`, `Content-Type: application/javascript+module`). `assets.config.run_worker_first` vem do `wrangler.jsonc` quando declarado. Rotas/domínios personalizados **não** são tocados: vivem fora do corpo do script e um PUT de conteúdo não os remove — foram provisionados na criação do Worker.
6. **Binding de assets explícito (Ticket #86):** quando o `wrangler.jsonc` declara `assets.binding`, o `metadata.bindings` do PUT inclui `{ "type": "assets", "name": <nome declarado> }` — o nome vem da declaração, nunca hardcoded. A Cloudflare **não** cria `env.ASSETS` a partir do `metadata.assets`: sem a entrada explícita, `env.ASSETS` é `undefined` e qualquer Worker que o use rebenta em todas as rotas de asset (provado ao vivo na Banca, laudo tulipa-infra#277: `TypeError: Cannot read properties of undefined (reading 'fetch')`, HTTP 500/1101). Site sem `assets.binding` declarado não ganha binding nenhum. `_headers`/`_redirects` da árvore de assets aplicam-se por constarem do manifesto de assets carregado — o `collect_site_assets` inclui-os como qualquer outro ficheiro da árvore; a aplicação efetiva ao runtime confirma-se ao vivo, pós-reimplantação (a tranche do #86 garante a inclusão no manifesto com teste hermético e não declara paridade além disso).
6. **Modo simulado:** com `CloudflarePagesConfig.simulated`, a publicação constrói o mesmo corpo multipart e devolve o relatório sem rede — nenhum teste bate na Cloudflare (padrão `KOMBINAT_SIMULATED_*` da casa).

### 20.2 Árvore de Decisão Técnica (Natasha)

- **Por que o manifesto publicado é a fonte do bundle, e não o registo da Gambi?** No modelo `ci_ready` (gossnab#111) o manifesto é o conjunto fechado da entrega: quem produz o bundle é a CI do GitHub e a `location`/`digest` dele são o contrato. Voltar a subir o bundle pro registo da forja recriaria o job `deploy-site` aposentado no banca#131.
- **Por que a guarda casa o SHA do manifesto, e não a versão da entrega?** O despacho `cd` regista o SHA no campo `version` (contrato do §4.2.1 do Gossnab) e o `kn delivery` recebe a versão da entrega nos argumentos — o SHA só existe no manifesto. Casar (app, kind, SHA do manifesto) é o que impede invocação manual ou manifesto velho de virar publicação sem checks verdes.
- **Alternativa descartada:** receber o manifesto por argumento novo no `kn delivery`. O despacho do Gossnab já emite os argumentos atuais e o manifesto publicado na URL padronizada é a fonte que a recuperação do próprio Gossnab usa — um canal só, sem contrato novo entre os repos.
- **Alternativa descartada:** continuar com `wrangler deploy` num job qualquer. Foi o desenho do banca#93 dentro da CI da forja; com o `.forgejo/workflows/` aposentado, a publicação é da delivery, via API, com o mesmo efeito (módulo + assets).
- **Por que o binding de assets vai explícito no `metadata.bindings`?** A premissa original do #77 — "o binding de assets é implícito no `metadata.assets`" — estava errada e custou a vitrine da Banca: o PUT sem a entrada `{ "type": "assets", "name": ... }` publica um Worker com `bindings: []`, `env.ASSETS` `undefined` e exceção em toda rota de asset (laudo tulipa-infra#277, exceção capturada via tail na Cloudflare). O wrangler inclui a entrada explicitamente; a paridade com ele é a regra. *Alternativa descartada:* derivar o nome do binding por convenção (`ASSETS`) em vez de o ler do `wrangler.jsonc` — o nome é declaração do site (a Banca declara `ASSETS`, outro site pode declarar outro), e convenção silenciosa é a classe de premissa que criou este defeito.
- **Resolução do Ticket #77:** módulo `src/cd/site_bundle.rs` (manifesto, guarda, digest, desempacotamento e orquestração com publicador injetável), publicação de Worker em `src/cd/pages.rs` (`publish_worker_site` + construtor puro do corpo multipart), consulta de despachos `cd` no `GossnabClient`; testes herméticos em `tests/site_bundle_spec.rs` e `tests/pages_spec.rs`.

## 21. Curadoria da Banca pós-Forgejo Actions (Ticket #78)

### 21.1 Árvore de Decisão (Natasha)

O aposentado `curate-and-deploy` (`.forgejo/workflows/dispatch.yml` da Banca) reagia a `repository_dispatch: release-published` e corria o `banca_pipeline.py` na CI da forja, commitando os JSONs do catálogo de volta na main da Banca. Com o Actions da Gambi desligado, release nova de app não atualizava o catálogo servido pelo Worker. A decisão:

- **Gatilho: o Kombinat encadeia a curadoria ao fim da própria delivery que mexeu no catálogo.** Quem publica binário (`[binaries]`) ou APK (`[mobile]`) de um app no `kn delivery` dispara, na mesma execução e depois do sucesso da frente, a curadoria daquele (app, canal, versão). *Alternativa descartada:* o Gossnab despachar uma curadoria separada — exigiria kind e contrato novos no Gossnab para um fato que o Kombinat já tem na mão ao fim da delivery; o encadeamento mantém um executor só e a idempotência num lugar só. *Alternativa descartada:* ressuscitar um dispatch na forja — o Actions da Gambi está aposentado por decisão da casa.
- **Executor: o Kombinat, correndo a receita declarada da própria Banca.** A lógica de catálogo (auditoria, retenção, manifestos) vive no repo da Banca (`scripts/banca_pipeline.py` e as libs irmãs) e é a SSOT do formato — o Kombinat não porta essa lógica pra Rust. Ele clona `lumen/banca` na main, monta o payload da publicação (app, canal, versão, assets com filename e sha256 lidos dos pacotes da Gambi), corre a receita no checkout e integra o resultado por **branch + PR + merge via API** (a maquinaria da cascata, §17) — nunca push direto na main. O merge na Banca dispara a CI dela, o `ci_ready` e a delivery de site do §20: o catálogo atualizado chega à ponta pelo caminho normal.
- **Idempotência:** livro-razão JSON da curadoria por (app, canal, versão) — reexecutar a mesma delivery não abre segundo PR nem duplica a versão no catálogo (a própria receita também é idempotente por versão; o livro torna a não-duplicação observável antes do clone).
- **Falha ruidosa:** erro de receita, de clone ou de PR volta como erro nomeado `ERR_CURATION_*` e saída não-zero da delivery (a frente que publicou não é revertida, mas a execução não se declara concluída) — o mesmo tratamento da notificação de deployment do §18. Nada de curadoria falhada em silêncio.

### 21.2 Contrato e Fluxo

1. **Comando:** a curadoria roda encadeada no `kn delivery --app <app>` após as frentes `[binaries]`/`[mobile]`, e isolada pelo subcomando `kn curate --app <app> --channel <canal> --version <versão>` (mesma função, para reprocessamento manual idempotente).
2. **Payload:** `{app, channel, version, commit, repo_slug: "lumen/<app>", assets: [{filename, sha256, url}]}` — montado por `build_pipeline_payload` em `src/cd/curation.rs`; os assets vêm da listagem de pacotes da Gambi do (app, versão), com sha256 calculado dos bytes.
3. **Receita:** no checkout de `lumen/banca`, `python3 scripts/banca_pipeline.py --payload-file <payload> --catalog site/downloads/catalog.json`, sem token de forja (a abertura de issue de falha da receita é da via antiga; aqui quem reporta é o Kombinat, pelo erro nomeado e pelo evento de deployment).
4. **Integração:** diff em `site/downloads/` → branch `curadoria/<app>-<versão>` → PR na Gambi → merge só com o verde lido no run (maquinaria da cascata). Sem diff, sem PR: a curadoria declara "nada a integrar".
5. **Livro-razão:** caminho por `KOMBINAT_CURATION_LEDGER` ou `<dir>/.kombinat-curation.json`; registo só depois da integração confirmada (ou da declaração de nada a integrar).

### 21.3 Resolução

Módulo `src/cd/curation.rs` (payload, livro-razão, executor com receita e forja injetáveis) e subcomando `kn curate` + encadeamento no `kn delivery` em `src/cli.rs`; testes herméticos em `tests/curation_spec.rs` com repo local de verdade e forja falsa.

## 22. Download do Bundle de Site em Streaming (Ticket #84)

### 22.1 Contrato e Fluxo

1. **Streaming pra ficheiro temporário:** o download do bundle da `location` do manifesto (§20) grava o corpo da resposta em ficheiro temporário, em blocos, **sem carregar o bundle inteiro em RAM** e sem limite implícito de tamanho do cliente HTTP. O limite de corpo implícito do `read_to_vec()` do ureq (10 MiB) **não** se aplica a este caminho.
2. **Digest sobre o stream:** o SHA-256 é calculado incrementalmente sobre os blocos lidos; ao fim do download, o digest calculado é comparado ao `digest` do manifesto — divergiu, `ERR_SITE_BUNDLE_DIGEST_MISMATCH` e nada publica (o ficheiro temporário é descartado). A conferência continua a ser bit a bit e anterior a qualquer extração.
3. **Manifesto com limite apertado:** a leitura do manifesto (`fetch_ci_ready_manifest`) mantém o comportamento atual — manifesto é documento pequeno e o limite implícito do cliente é uma guarda, não um defeito. Só o caminho do bundle muda.
4. **Erros nomeados:** falha de rede/HTTP no download segue `ERR_SITE_BUNDLE_UNREACHABLE`; falha de escrita do temporário é erro nomeado próprio. Sem fallback silencioso pra leitura em memória.

### 22.2 Árvore de Decisão Técnica (Natasha)

- **Por que streaming, e não só elevar o limite?** Elevar o teto (ex.: 512 MiB) resolveria a Banca de hoje (bundle de 49.217.698 bytes, ~47 MiB), mas manteria o bundle inteiro em RAM e deixaria um teto novo pra morder no próximo site maior. O streaming elimina a classe do problema: o tamanho do bundle deixa de ser uma variável do caminho de download. *Alternativa recusada:* elevar o limite com constante nomeada — fica como plano B se o streaming se provar desproporcional no desenho local.
- **Por que o digest continua antes da extração?** O manifesto é o conjunto fechado da entrega (§20): publicar bytes diferentes dos que a CI declarou é exatamente o que a conferência existe pra impedir. Calcular sobre o stream não muda o ponto de conferência — só muda onde os bytes moram enquanto são conferidos.
- **Resolução do Ticket #84:** `src/cd/site_bundle.rs` (download em streaming + digest incremental + despacho a partir do ficheiro) e chamada em `src/cli.rs`; testes herméticos com serviço HTTP local em `tests/site_bundle_spec.rs`.
