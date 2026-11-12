# Especificação Técnica — Ticket #11: Alinhar Conformidade GOST 3.0 e Compilação no Kombinat

## 1. Contexto & Motivação
O repositório `kombinat` opera como o motor autônomo de Continuous Deployment (CD), despacho de artefatos para a Banca e deploy de stacks via SSH nos servidores. Com a evolução normativa, sua conformidade precisava ser elevada de GOST 2.0.0 para a metanorma fundamental GOST 3.0.0 e perfil operacional Lilya 2.1.0.

## 2. Decisão Arquitetural
- **Elevação Normativa:**
  - `GOSTVER` atualizado para `GOST_VERSION="3.0.0"` e `GOST_PROFILE_URL="https://lilya.2lp.in/2.1.0/profile.md"`.
  - Adicionado manifesto canônico `.gost/metadata.json` com `schema_version = 1`.
  - Inserido rodapé canônico transfeminista em `README.md`.
- **Eliminação de Manifesto Estático Proibido:**
  - `kombinat.toml` movido da raiz para `config/kombinat.toml`, cumprindo a regra `LILYA-005` e preservando o fallback de leitura no aplicativo e testes.
- **Esteira e Quality Gate:**
  - Catálogo de regras declarativas sincronizado em `.rules/rules.toml`.
  - Quality gate aprovado com 100% de conformidade no `cccp check`, testes unitários/integração, `cargo fmt` e `cargo clippy`.

## 3. Alternativas Descartadas (Para a Natasha)
- **Alternativa Descartada 1: Manter `kombinat.toml` na raiz ignorando a regra `LILYA-005`.**
  *Motivo do Descarte:* Fere o decreto operacional que proíbe manifestos estáticos de pacotes na raiz, mantendo dívida técnica e quebrando a auditoria de conformidade.
- **Alternativa Descartada 2: Desativar a regra `LILYA-005` no repositório.**
  *Motivo do Descarte:* A regra existe justamente para garantir que o SSOT do ecossistema seja a API viva do `gossnab`. Mover para `config/` respeita tanto a regra quanto a necessidade de configuração local do serviço.

## 4. Verificação
- `cccp check` emitindo 100% de conformidade (7 checks PASS).
- `cargo test --all-targets` aprovado com 100% de sucesso.
- `cargo fmt --check` e `cargo clippy --all-targets -- -D warnings`.
