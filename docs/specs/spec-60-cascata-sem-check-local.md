# Especificação Técnica — Ticket #60
## Cascata sem `cargo check` local — o portão passa a ser a CI do PR do bump

### 1. Contexto e Problema
A cascata de bumps (Cargo e GOST) hoje, em `src/cd/cascade.rs`: clona o downstream, aplica o bump, roda `cargo update` e **`cargo check --workspace` local** (só no caminho Cargo) e dá **`git push origin main` direto**. Dois problemas, pelas decisões da Lumen de 2026-12-15 (complementos 5 e 6 do pacote, macro lumen/gost#50): (1) o check local é a versão fraca (só compila) de uma verificação que a CI do PR faz completa (fmt, clippy, suíte) — manter os dois é pagar a compilação duas vezes pelo sinal pior, e o desenho novo quer **nenhuma compilação de rotina nos obis**; (2) o push direto na main fere o **merge exclusivo da forja** (lumen/gost#67, trava no lumen/cccp#212): integração de branch é ato da forja, via PR e API. O portão muda de lugar, não some.

### 2. Árvore de Decisões (Registro para a Natasha)
- **Decisão: o bump vira branch + PR na forja, e o merge é via API da Forgejo, só com verde lido no run.** `clone_commit_and_push` é substituída por `clone_commit_and_open_pr`: clone, mutação do bump (sem o bloco de pré-validação por compilação), commit na branch `cascade/bump-<pacote>-<versão>`, push **da branch**; abertura do PR via API; acompanhamento do status combinado do commit do PR (`GET /commits/{sha}/status`) com orçamento de tentativas; verde → `POST /pulls/{n}/merge`; o estado lido de volta da forja é a verdade do merge (complemento 6).
  - *Alternativa descartada:* manter o push na main e só remover o check.
  - *Motivo:* sem o PR não há onde o portão novo morar, e o push direto continuaria ferindo o merge exclusivo da forja.
- **Decisão: vermelho não mergeia, não retenta em loop e fica visível.** O resultado do bump é um `BumpOutcome` tipado: `Merged`, `NoChanges`, `DryRun`, `Red { pr, status }` (com os contextos e URLs do run no relatório do chamador) ou `Pending { pr }` (orçamento de espera esgotado, PR aberto). Falha de cascata vira PR vermelho explícito na forja, não travamento silencioso em casa.
- **Decisão: a porta da forja é um trait injetável (`BumpForge`)**, com a implementação de produção sobre a API da Forgejo (`ForgejoBumpForge`, auth `token` no padrão do arquivo) e dublês em memória nos testes — mesmo padrão de portas do restante do CD (GOST-27). A espera entre consultas é injetável (`sleeper`), com orçamento configurável por env (`KOMBINAT_CASCADE_CI_ATTEMPTS`, padrão 40; `KOMBINAT_CASCADE_CI_INTERVAL_SECS`, padrão 30).
- **Decisão: `cargo update` permanece; só a pré-validação por compilação sai.** O update resolve o índice e atualiza o `Cargo.lock` do bump — sem ele o PR nasceria com o lockfile velho. Ele não compila nada. O caminho GOST (que não tinha check; roda `cccp repo assemble` para gerar o conteúdo do bump) usa a mesma integração nova (branch + PR + merge via API).
  - *Alternativa descartada:* remover também o `cargo update` e deixar o lockfile pra CI.
  - *Motivo:* o PR do bump deve ser autocontido (manifesto + lockfile coerentes); a CI valida, não produz o bump.

### 3. Desenho
- `pub trait BumpForge`: `create_or_find_pr(repo, head_branch, title, body) -> Result<PrInfo, String>` (cria ou reusa PR aberto da mesma branch — reexecução da cascata é idempotente), `combined_status(repo, sha) -> Result<CombinedStatus, String>`, `merge_pr(repo, number) -> Result<bool, String>` (dispara o merge e relê `merged` da forja).
- `pub struct PrInfo { number, head_sha }`; `pub struct CombinedStatus { state, contexts: Vec<(String, String, String)> }` (contexto, status, URL do run).
- `pub fn await_ci_and_merge(forge, repo, pr, max_attempts, sleeper) -> Result<BumpOutcome, String>`: consulta o status; `success` → merge e `Merged`; `failure`/`error` → `Red` sem mergear; pendente até o orçamento → `Pending`. Sem loop infinito, sem retry de merge.
- `clone_commit_and_open_pr(forge_url, owner, repo, token, commit_msg, dry_run, forge: &dyn BumpForge, mutator) -> Result<BumpOutcome, String>`: clone raso como hoje; `git checkout -b cascade/bump-...`; mutador; sem diff → `NoChanges`; `dry_run` → imprime e `DryRun` (sem push, sem PR); commit; push da branch; PR; `await_ci_and_merge`.
- `execute_cascade` (Cargo e GOST) passa a tratar `BumpOutcome`: `Merged`/`DryRun` contam como atualizados (semântica atual do `did_push`); `Red`/`Pending` são reportados com PR e run identificados e **não** contam; `Err` segue como adiamento reportado.
- O bloco de pré-validação por compilação do mutador Cargo é removido; nenhum outro ponto do caminho do bump invoca compilação local de verificação.

### 4. Critérios de Aceite
- [ ] Bump com CI verde mergeia sem nenhuma compilação local no caminho (o teste de regressão garante a ausência da invocação de verificação por compilação no fonte da cascata, e os testes de fluxo provam branch+PR+merge via API).
- [ ] Bump com CI vermelha não mergeia e o PR permanece aberto, com o run vermelho identificado/registrado no relatório.
- [ ] Nenhum `cargo check` é invocado em nenhum ponto do caminho do bump.
- [ ] Testes aprovados (`cascade_pr_spec` + `cascade_spec` existente) e suíte do repo verde.
