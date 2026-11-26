# Spec #46 — Publicar APK sob `pratilera/` no R2 e extrair `versionCode` real

- **Ticket:** `#46`
- **Escopo:** `src/cd/pratilera.rs`, `tests/pratilera_r2_spec.rs`

## Contexto e Problema
1. `deliver_mobile_from_gambi` gravava o APK assinado apenas na raiz do bucket R2 (`<app>.apk`), enquanto o manifesto `pratilera/index-v1.json` fica sob o prefixo `pratilera/` com `apkName: "<app>.apk"`. Clientes F-Droid e requisições relativas a `/pratilera/<app>.apk` recebiam `HTTP 404`.
2. `deliver_mobile_from_gambi` passava `version_code = 1` fixo para `build_pratilera_index_v1`, impedindo atualizações em clientes F-Droid.

## Árvore de Decisões
1. **Chave do objeto no R2 (`<app>.apk` vs `pratilera/<app>.apk` vs ambos):**
   - *Alternativa descartada:* mover exclusivamente para `pratilera/<app>.apk`. Quebraria links diretos e clientes que usam `repo.address` (`https://bucket.2lp.in`) concatenado com `apkName`.
   - *Escolha adotada:* **upload duplo** em `<app>.apk` e `pratilera/<app>.apk` via helper `pratilera_r2_apk_keys(app)`. Garante `HTTP 200` nos dois caminhos sem quebrar retrocompatibilidade.
2. **Extração de `versionCode` (`aapt2` vs parser de versão):**
   - *Alternativa descartada:* exigir `aapt2` no container `gossnabd`. O runtime de produção possui apenas `apksigner`, portanto `aapt2` falharia em produção.
   - *Escolha adotada:* função `resolve_apk_version_code(apk_path, version)` que tenta `aapt2 dump badging` quando disponível no `PATH` e faz fallback determinístico para o número de build `-dev.<N>` (ou `major * 10000 + minor * 100 + patch` em releases semver).

## Critérios de Aceite
- `pratilera_r2_apk_keys("mocambo")` retorna `["mocambo.apk", "pratilera/mocambo.apk"]`.
- `resolve_apk_version_code` extrai `94` de `0.3.0-dev.94+20261124.3f981b0-dev.20261125.ca7a1ca`, `211` de `0.6.0-dev.211+20261125.b2df7ca`, e `10203` de `1.2.3`.
- `deliver_mobile_from_gambi` envia o APK assinado para ambas as chaves no R2 e passa o `version_code` resolvido para `build_pratilera_index_v1`.
