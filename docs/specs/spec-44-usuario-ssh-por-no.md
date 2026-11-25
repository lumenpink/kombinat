# Especificação Técnica — Ticket #44
## Mapeamento de Usuário SSH por Nó no Deploy (`obione` / `obitwo` -> `ubuntu`)

### 1. Contexto e Problema
No container `gossnabd`, a variável global `DEPLOY_SSH_USER=lumen` é definida para deploys no nó local `obizero`. Porém, nos nós remotos `obione` e `obitwo`, o usuário SSH de deploy é `ubuntu`. Como `SshDeployConfig::from_env(host)` usava `DEPLOY_SSH_USER` indistintamente, todos os deploys de stacks em `obitwo` (`tatupeba`, `fuxico`) falhavam com `lumen@obitwo: Permission denied (publickey)`.

### 2. Árvore de Decisões (Registro para a Natasha)
- **Decisão: Resolução de usuário por nó com override específico por host**
  - Ordem de precedência em `SshDeployConfig::from_env(host)`:
    1. Variável de ambiente específica `DEPLOY_SSH_USER_<HOST_UPPER>` (ex.: `DEPLOY_SSH_USER_OBITWO`), permitindo sobrescrita pontual por nó.
    2. Regra canônica por nó: `obione` e `obitwo` usam `"ubuntu"`.
    3. Fallback para `DEPLOY_SSH_USER` (ou `"lumen"` se ausente) para `obizero` e demais hosts.
  - *Alternativa descartada:* Remover `DEPLOY_SSH_USER=lumen` do `compose.yaml` do `gossnabd` sem tratar no `kombinat`.
  - *Motivo:* Se o `compose.yaml` ou algum ambiente futuro definir `DEPLOY_SSH_USER=lumen`, o `kombinat` continuará funcionando corretamente para `obione` e `obitwo` sem exigir alteração de infraestrutura.

### 3. Critérios de Aceite
- [x] `SshDeployConfig::from_env("obione").user == "ubuntu"`
- [x] `SshDeployConfig::from_env("obitwo").user == "ubuntu"`
- [x] `SshDeployConfig::from_env("obizero").user == "lumen"` (ou `DEPLOY_SSH_USER` se definido)
- [x] `DEPLOY_SSH_USER_<HOST>` sobrescreve qualquer default.
