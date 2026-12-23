# CI e espelho no GitHub

Contrato permanente de como a CI do kombinat roda.

## Canônica e papéis

- A forja canônica é a Gambi (`gambi.2lp.in/lumen/kombinat`): código,
  tickets, PRs, ciclo cccp e merges nascem e fecham lá.
- O GitHub (`github.com/lumenpink/kombinat`) é espelho público por push
  mirror (`sync_on_commit`) e **executor de toda a CI** — checks e
  publicação de artefatos (decisão da Lumen, 2026-12-20: toda a CI roda
  no GitHub, teste e deploy de artefato; a entrega em casa é camada
  separada, do próprio Kombinat sob despacho do Gossnab).
- O runner local da forja está aposentado, salvo caso pontual decidido
  por ela; o Actions da Gambi está desligado nos repos.

## Workflow único

`.github/workflows/ci.yml` é o único workflow do repo. O
`.forgejo/workflows/` foi removido por inteiro (kombinat#72). Todos os
jobs carregam a guarda `if: github.server_url == 'https://github.com'`:
se a Forgejo ler o arquivo pelo fallback, os jobs são pulados sem
custo.

Jobs:

- `check` — `cargo fmt --check`, `cargo clippy --all-targets -- -D
  warnings`, `cargo test --all-targets` e a auditoria cccp condicional,
  que se auto-omite onde o binário não existe. Em `ubuntu-latest`, sem
  contêiner e sem registro interno: as dependências do `Cargo.lock` são
  todas do crates.io.
- `publish-kn` — roda em push pra `main` ou em `workflow_dispatch` na
  `main`, sempre depois do `check` verde. Builda o binário `kn`
  estático pra `x86_64-unknown-linux-musl` (mesma receita do antigo
  `publish-nightly`: `cargo zigbuild` com `+crt-static`, com fallback
  pro `cargo build` da target) e publica nas **releases do GitHub do
  próprio repo**:
  - canal rolante `nightly` (prerelease): assets `kn` e
    `kn-linux-amd64`, substituídos a cada publicação (`--clobber`);
  - release versionada: publicada **exclusivamente** na tag ancorada
    `v<X.Y.Z>` de uma release limpa (quando `VERSION` casa estritamente
    com `X.Y.Z`, sem sufixo `-dev`/pré-release nem metadado `+`), e
    somente quando a tag `refs/tags/v<X.Y.Z>` já existe no espelho
    `origin` (selada na Gambi via `cccp tag` e replicada pelo push
    mirror), com asset `kn` e guarda `--verify-tag` no `gh release create`.
    Versões `-dev` (ou com metadado `+`) nunca geram tag nem release
    versionada.

  **Árvore de decisão (publish-kn vs. espelho da Gambi):**
  - *Por que não calcular `${BASE_VER}+${DATE_STAMP}.${GIT_SHA}` nem
    passar `--target "$GITHUB_SHA"`?* O push mirror periódico da Gambi
    poda no GitHub qualquer tag que não exista na forja canônica; a tag
    calculada desaparecia no sync seguinte e o GitHub convertia a
    release em `draft` (`untagged-*`), causando 404 na rota versionada
    do `kn`.
  - *Alternativa descartada:* criar tags `-dev` ou tags só no GitHub, ou
    desligar a poda do espelho. Pela regra permanente de 2026-12-23, tags
    são sempre de release limpa (`v<X.Y.Z>`) nascidas na Gambi; versão
    `-dev` não gera tag nunca. Verificar `git ls-remote --exit-code --tags
    origin "refs/tags/${TAG}"` antes e usar `--verify-tag` impede que
    uma publicação crie tag órfã no GitHub antes do sync do espelho.

  O build roda dentro da imagem cross da fábrica servida pelo GHCR
  público, referenciada **pelo contexto do repo** (ver
  Desacoplamento): `docker run` com a imagem resolvida no passo de
  resolução, sem segredo de infra. A publicação usa só o
  `GITHUB_TOKEN` do run (`contents: write`) via `gh`, já presente no
  runner.

## Endereço canônico do artefato

O ponto de consumo do `kn` passa a ser a URL estável da release do
próprio repo:

```text
https://github.com/${{ github.repository }}/releases/download/nightly/kn
```

que no repo canônico resolve pra
`https://github.com/lumenpink/kombinat/releases/download/nightly/kn`.

Ela substitui o canal `nightly` dos Generic Packages da Gambi
(`https://gambi.2lp.in/api/packages/lumen/generic/kombinat/nightly/kn`),
de onde o `Dockerfile` do gossnab baixa o `kn` hoje. A troca do
endereço no consumidor é do veículo tulipa-infra#228; este contrato
registra o endereço novo e o antigo que ele aposenta.

## Desacoplamento (decisão dela, 2026-12-21 — gossnab#124, gosplan#32)

- Nenhum endereço da infra dela hardcoded no workflow: nomes de
  imagem, endpoints e destinos de artefato derivam do contexto do
  próprio repo (`github.repository`, `github.repository_owner`) ou de
  variáveis do repo.
- A imagem de build é resolvida assim: se a variável de repo
  `KN_BUILD_IMAGE` estiver setada, ela manda; senão, o padrão é
  `ghcr.io/${{ github.repository_owner }}/gost-ci-cross:latest` —
  derivada do dono do repo, nunca um nome literal da fábrica.
- Passo que depender de variável do repo não setada é **pulado como
  verde**: quem clonar e rodar o workflow sem a infra dela vê a
  esteira passar. O `publish-kn` só existe em push/`workflow_dispatch`
  na `main`; em PR e em qualquer outro contexto a esteira é só o
  `check`.

## Deploy em casa

Fora deste workflow: quem consome o `kn` (a imagem do gossnabd) baixa
o binário do endereço canônico acima no próprio build. Este workflow
nunca faz SSH, `docker compose` nem reset de contêiner, e não fala com
a Gambi.

## Regra de sincronia

Quem muda os jobs muda no mesmo ciclo o teste de contrato —
`tests/github_workflow_test.rs` — que trava: a guarda, os comandos de
check, a publicação derivada do repo (release `nightly` + versionada),
a resolução da imagem por variável/contexto, a ausência do
`.forgejo/workflows/` e a ausência de endereços da infra e de segredos
além do `GITHUB_TOKEN`.

Nenhum workflow declara o par `no_proxy`/`NO_PROXY` em `env`: o
compilador de workflows do GitHub trata chaves de `env` sem distinguir
caixa e rejeita o arquivo inteiro com as duas juntas.

## Histórico

Até 2026-12-20 a CI era dividida: `.forgejo/workflows/ci.yml`
canônico com `check` + `publish-nightly` (build estático do `kn` e
upload pros Generic Packages da Gambi, com segredo da forja) e
`.github/workflows/ci.yml` como espelho só de checks, com Actions do
espelho habilitado via API em 2026-12-16 (ticket #65, migração de CI
externa, onda 2). Aquele desenho está **superseded** por este contrato
e pelas decisões de 2026-12-20/21.
