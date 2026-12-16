# CI e espelho no GitHub

Contrato permanente de como a CI do kombinat se divide entre as duas forjas.
Introduzido no ticket #65 (migração de CI externa, onda 2).

## Canônica

A forja canônica é a Gambi (`gambi.2lp.in/lumen/kombinat`): tickets, PRs,
ciclo cccp e releases nascem e fecham lá. O GitHub
(`github.com/lumenpink/kombinat`) é espelho público (vitrine) e runner
externo de checks, alimentado por push mirror da Gambi
(`sync_on_commit`, conferido sincronizado em 2026-12-16).

A virada de canônica pro GitHub é decisão separada, fora deste contrato:
enquanto ela não for tomada, issues e PRs vivem na Gambi.

## Workflows

- `.forgejo/workflows/ci.yml` — workflow canônico da Gambi. Roda o job
  `check` (fmt, clippy, testes e auditoria cccp condicional, em
  `ubuntu-latest`, sem contêiner hermético) e o job `publish-nightly`
  (build estático do `kn` e upload pros Generic Packages da Gambi, com
  segredo da forja, só em push na main). O `publish-nightly` é publish/CD
  interno e continua exclusivo deste arquivo; ele roda na imagem
  hermética `ghcr.io/lumenpink/gost-ci-cross:latest` — a mesma imagem da
  fábrica, servida pelo GHCR público, sem depender do registro interno
  pra puxar a imagem.
- `.github/workflows/ci.yml` — espelho de checks pro GitHub Actions.
  Contém **somente** o job de checks, equivalente ao job `check`
  canônico (mesmos comandos, mesma ordem), em `ubuntu-latest`, sem
  contêiner e sem segredos: as dependências do `Cargo.lock` são todas do
  crates.io, então o job não precisa de registro interno. O passo de
  auditoria do cccp é condicional e se auto-omite onde o binário não
  existe, como no canônico. O job tem a guarda
  `if: github.server_url == 'https://github.com'`: se a Forgejo ler este
  arquivo pelo fallback, o job é pulado sem custo.

Como nenhum dos dois jobs de checks usa contêiner, o passo de
`safe.directory` dos espelhos com job em contêiner não se aplica aqui.
Nenhum dos workflows declara o par `no_proxy`/`NO_PROXY` em `env`; o
espelho do GitHub não deve introduzi-lo (o compilador de workflows do
GitHub trata chaves de `env` sem distinguir caixa e rejeita o arquivo
inteiro com as duas juntas).

O Actions do espelho precisa estar habilitado no GitHub (repo criado
por push mirror nasce com Actions desabilitado; habilitado via API em
2026-12-16, no ticket #65).

## Regra de sincronia

Quem muda o job de checks muda os dois arquivos no mesmo ciclo,
mantendo comandos e ordem idênticos. O teste
`tests/github_workflow_test.rs` trava a equivalência, a guarda, a
ausência de segredos, de publish/CD e de host interno no workflow do
GitHub, e o host GHCR da imagem do `publish-nightly` no canônico.
