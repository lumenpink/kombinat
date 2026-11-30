# Especificação Técnica — Ticket #50: Barreira Topológica e Bump Consolidado na Cascata Cargo

- **Ticket:** [#50](https://gambi.2lp.in/lumen/kombinat/issues/50)
- **Branch:** `feat/50-barreira-topologica-e-bump-consolidado`
- **Módulo:** `src/cd/cascade.rs`
- **Responsável:** Lumen Pink & Antigravity

---

## 1. Contexto e Problema

Em dependências diamante (como `joaju-csv` -> `joaju-pedigree` e `joaju-table` -> `joaju`, ou `joaju-table` -> `joaju-markdown` -> `joaju`), o disparo imediato de `kn cascade --kind cargo` gerava bumps prematuros quando apenas um dos pacotes intermediários publicava enquanto outro ancestral transitivo ainda estava na fila ou em execução na CI da Gambi.

Como vários `Cargo.toml` usam pinagem exata (`=...`), o bump parcial deixava o consumidor final (`joaju`) com restrições conflitantes ou desatualizadas, falhando a compilação/resolução e desperdiçando execuções no runner.

---

## 2. Árvore de Decisão e Alternativas Descartadas (Para a Natasha)

- **Opção A (Descartada) — Remover todos os pins `=` manualmente nos `Cargo.toml`:**
  - *Motivo do descarte:* não evita múltiplos disparos redundantes no consumidor final nem resolve quebras de API quando duas crates irmãs precisam convergir juntas.
- **Opção B (Descartada) — Construir fila de estado distribuída externa apenas para cascata:**
  - *Motivo do descarte:* aumenta complexidade operacional desnecessariamente; a fila real de execução já existe na API de Actions da Gambi e o `gossnab` já executa reconciliação periódica.
- **Opção C (Escolhida) — Barreira Topológica + Consolidação Multi-Dependência + Pré-validação `cargo check`:**
  1. **Grafo de dependências:** extrair de todos os `Cargo.toml` (e membros de workspace) as dependências com `registry = "gambi"`.
  2. **Barreira de ancestrais:** antes de atualizar o repositório `R`, calcular todos os ancestrais transitivos de `R` no grafo (excluindo `package` recém-publicado e `R`) e consultar `/api/v1/repos/{owner}/{anc}/actions/runs?limit=5`. Se qualquer ancestral tiver run ativa (`running`, `waiting`, `queued`), adiar o bump de `R`.
  3. **Bump consolidado:** quando todos os ancestrais estiverem ociosos, consultar a versão mais recente de **todas** as dependências Gambi de `R` (`/api/v1/packages/{owner}?type=cargo&q={dep}`) e aplicar todas as atualizações pendentes em um único commit (`chore(deps): bump ...`).
  4. **Pré-validação antes do `push`:** após `cargo update` das dependências alteradas, executar `cargo check --workspace` (ou `cargo check`) no clone temporário antes de commitar e enviar; se falhar, abortar o bump daquele repositório com aviso, sem enviar commit quebrado para a `main`.

---

## 3. Critérios de Aceite

1. `extract_gambi_dependencies` identifica corretamente todas as dependências `registry = "gambi"` de um `Cargo.toml` (incluindo workspace members).
2. `collect_transitive_ancestors` retorna todos os ancestrais transitivos sem entrar em loop caso haja ciclo e excluindo o próprio pacote e o alvo.
3. `apply_consolidated_cargo_bumps` aplica múltiplas atualizações de dependências Gambi em um único passo sem duplicar ou perder pins `=`.
4. `cascade_spec.rs` cobre extração, ancestralidade transitiva, decisão de barreira com runs ativas/ociosas, consolidação multi-dependência e teste de mutação.
