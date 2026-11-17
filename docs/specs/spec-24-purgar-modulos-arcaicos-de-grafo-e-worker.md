# Especificação — Ticket #24: Purgar Módulos Arcaicos de Grafo e Worker (`refactor(cd)`)

## 1. Contexto e Motivação
Nas primeiras iterações do ecossistema, o Kombinat foi concebido com módulos de grafo estático (`src/graph.rs`) e inspeção de repositórios locais do desenvolvedor (`src/worker.rs`) para aplicar bump de dependências downstream e clonar branches locais.
Com o amadurecimento da arquitetura:
1. O grafo e a resolução de dependências downstream passaram a ser responsabilidade centralizada do **Gossnab** (`gossnab catalog` / `gossnab cascade`).
2. O confinamento hermético do Kombinat impede o acesso ao sistema de arquivos do desenvolvedor (`~/src`). O Kombinat opera em contêiner de CD, interagindo estritamente via APIs HTTP com o Generic Package Registry da Gambi e o Gossnab.
3. Os módulos `src/graph.rs` e `src/worker.rs` tornaram-se código morto e dívida técnica, acoplando indevidamente o Kombinat a responsabilidades de CI e bump local.

## 2. Escopo da Purga
1. **Exclusão de Módulos:**
   - Remoção de `src/graph.rs` (estruturas obsoletas `ActionType`, `DownstreamAction`, `KombinatConfig`).
   - Remoção de `src/worker.rs` (auditoria de git de workspace local e clones efêmeros).
2. **Exclusão de Testes Obsoletos:**
   - Remoção de `tests/graph_spec.rs`.
   - Remoção de `tests/worker_spec.rs`.
3. **Limpeza de Re-exports e Dependências:**
   - Ajustar `src/lib.rs` removendo `pub mod graph;` e `pub mod worker;`.
   - Ajustar `src/gossnab.rs` removendo a dependência de `DownstreamAction` e `fetch_downstreams`.

## 3. Árvore de Decisão Técnica (Natasha)
- **Por que purgar em vez de manter deprecado?**
  A presença desses módulos confunde a divisão de papéis: novos testes ou colaboradores poderiam tentar utilizar o Kombinat para alterar repositórios no host. O Kombinat é um Daemon de Entrega Contínua (CD), não uma ferramenta de refatoração ou bump de código fonte.
- **Onde fica a propagação de releases?**
  No `gossnab`, via webhook `package: created`, que orquestra notificações e catálogos.
