# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- **cd:** curadoria da Banca pós-Forgejo Actions: o `kn delivery` que publica binário/APK encadeia a curadoria do (app, canal, versão) — payload montado dos pacotes da Gambi, receita declarada da Banca (`banca_pipeline.py`) em checkout e integração por branch + PR + merge via API, com livro-razão de idempotência e falha ruidosa `ERR_CURATION_*`; subcomando `kn curate` para reprocessamento manual (closes #78 - ph9)
- **cd:** delivery de site com Worker a partir do manifesto `ci_ready`: com `manifest_url` no `[sites]` do `delivery.toml`, o `kn delivery` confere o despacho `cd` vivo no Gossnab (app + SHA do manifesto), baixa o bundle da `location` com digest sha256 conferido e publica o Worker completo (módulo + assets) via API da Cloudflare; sem `manifest_url`, segue o caminho do registo genérico (closes #77 - ph9)
- **ci:** espelho de checks no GitHub Actions (`.github/workflows/ci.yml` só com o job de checks equivalente ao canônico, com guarda de `server_url`) e imagem do `publish-nightly` servida pelo GHCR (`ghcr.io/lumenpink/gost-ci-cross:latest`); publish/CD segue exclusivo da Gambi, contrato em `docs/ci-e-espelho-github.md` (closes #65 - ph9)
- **cd:** cascata sem verificação local por compilação: o bump vira branch + PR na forja e mergeia via API só com o verde lido no run; vermelho fica aberto e visível, sem push direto na main (closes #60 - ph9)
- **cd:** `kn redistribute --repo <dono>/<nome> --channel <dev|stable>` — busca artefatos compilados nas releases públicas do GitHub (estável na tag, dev na prerelease rolante) e redistribui pra Banca e pra Pratilera pelos destinos do `delivery.toml`, com idempotência por versão + SHA-256 (closes #59 - ph9)
- **cd:** `kn publish crate --repo <dono>/<nome> --sha <sha>` — publish da dev no registro Cargo da Gambi sob despacho do Gossnab: guarda de despacho vivo, checkout exato do SHA e `cargo publish --no-verify`; sem despacho, sem publish (closes #58 - ph9)

### Fixed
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
