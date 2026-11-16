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
   - **Pratilera:** Publica metadados e pacotes conforme perfil do app.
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
