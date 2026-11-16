# Especificação Técnica — Ticket #16
# Conversão do Kombinat em Executor CLI Puro e Purga do Daemon Axum

- **Ticket:** #16
- **Tipo:** `refactor(arch)`
- **Escopo:** Purgar daemon HTTP Axum, worker de polling e porta 4040; consolidar `kn` como binário CLI Unix puro invocado pelo Gossnab ou manualmente.

---

## 1. Contexto & Motivação

Originalmente, o Kombinat foi concebido com um daemon HTTP Axum interno ouvindo na porta 4040 e um worker periódico de background (300s) para resgatar artefatos pendentes contra o Gossnab (`/api/v1/artifacts/pending-cd`).
Com a consolidação do ecossistema Gosplan e a unificação da SSOT no Gossnab (`gossnabd`), a gestão da fila de webhooks e o catálogo oficial passaram a residir exclusivamente no Gossnab.
Manter um daemon HTTP redundante no Kombinat introduz complexidade operacional, duplicação de estados e processos ociosos. O Kombinat deve atuar como um executor especialista sob demanda: uma ferramenta CLI pura (`kn`) que recebe os parâmetros da entrega, realiza a validação criptográfica e despacho externo, e encerra retornando código de saída e relatório estruturado.

---

## 2. Decisões Arquiteturais (Árvore de Decisão para a Natasha)

- **Por que eliminar o servidor HTTP Axum do Kombinat?**
  - *Alternativa descartada:* Manter a porta 4040 e os endpoints `/hooks/*` ativos como contingência.
  - *Motivo do descarte:* O tráfego externo de webhooks já é recebido pelo `gossnabd`. Ter dois daemons escutando webhooks gera confusão sobre qual serviço possui o estado atual da entrega.
- **Como o Kombinat é invocado pelo Gossnab?**
  - O `gossnabd` orquestra a fila e invoca o binário `kn dispatch` assincronamente em uma task de background via `tokio::process::Command`.
  - O `kn` executa em processo isolado, consome as variáveis de ambiente necessárias (tokens da Gambi, chaves R2, chaves SSH) e reporta status no stdout/stderr.
- **Saída Estruturada:**
  - Todas as operações emitem mensagens amigáveis em modo padrão ou JSON estruturado quando a flag `--json` é informada, facilitando parsing por outros processos.

---

## 3. Interfaces e Comportamento

### 3.1 Subcomandos Clap (`src/cli.rs`)

```rust
#[derive(Subcommand, Debug, Clone)]
pub enum Commands {
    /// Despacha artefato para a Banca (R2) com validação SHA-256 e purga na Gambi
    Dispatch(DispatchArgs),

    /// Executa deploy de stack conteinerizada via SSH nos servidores
    Deploy(DeployArgs),

    /// Reverte uma stack conteinerizada para a versão/tag estável anterior
    Rollback(RollbackArgs),

    /// Exibe diagnóstico operacional e conectividade externa
    Status(StatusArgs),
}
```

Subcomando `Daemon` e aliases `serve` são completamente removidos.

### 3.2 Purga de Arquivos e Módulos

- `src/ingress.rs` e `src/worker.rs`: removidos ou condensados na lógica de despacho.
- `Cargo.toml`: purgar dependências `axum`, `tower`, etc. que só serviam ao servidor HTTP.

---

## 4. Critérios de Aceitação

1. O comando `kn --help` não deve exibir o subcomando `daemon` nem referências a portas HTTP.
2. A suíte de testes compila e passa sem dependência de runtime de servidor HTTP Axum.
3. Conformidade estrita (100%) no `cccp check --strict`.
