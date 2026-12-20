# Spec #70 — Nome de binário versionado na entrega da Pratilera

- **Ticket:** `#70`
- **Escopo:** `src/cd/pratilera.rs`, `src/cd/r2.rs`, `tests/pratilera_r2_spec.rs`, `tests/r2_and_pages_spec.rs`

## Contexto e Problema

`deliver_mobile_from_gambi` (`src/cd/pratilera.rs`) publica cada app sempre na mesma
chave do bucket R2 — `pratilera/<app>.apk`, via `pratilera_r2_apk_keys` — e os arquivos
do índice (`pratilera/index-v1.json` e `pratilera/index-v1.jar`) também têm nome estável.
Quando sai versão nova, o índice passa a declarar o hash do binário novo, mas a CDN
continua servindo o binário antigo do cache na mesma URL (`max-age` 14400 observado):
o Droid-ify baixa um APK cujo hash não bate com o índice e recusa a atualização por
integridade. Provado ao vivo com o Lauda `0.6.0-dev.316` em 2026-12-19 e de novo em
2026-12-20 — a instalação só saiu pelo link direto da origem.

## Árvore de Decisões

1. **Esquema do nome do binário (`<app>-<versao>.apk` vs `<app>-<versao>-<versionCode>.apk` vs nome estável):**
   - *Alternativa descartada:* manter o nome estável e resolver só com `Cache-Control`
     no binário. O defeito é a URL estável: enquanto a URL não muda, qualquer camada de
     cache entre a origem e o cliente pode servir a geração anterior sob o índice novo.
   - *Alternativa descartada:* incluir o `versionCode` no nome. A versão canônica já é
     única por publicação (contador dev + hash de build; o gost#87 proíbe republicar
     conteúdo diferente sob a mesma versão) — o `versionCode` seria redundante e o nome
     deixaria de ser a identidade legível do artefato.
   - *Escolha adotada:* **`pratilera/<app>-<versao>.apk`**, com a versão canônica
     verbatim, e o `apkName` do índice igual ao nome do arquivo versionado. Cada versão
     vira uma URL nova: o cache passa a trabalhar a favor e o artefato fica
     auto-descritivo (a identidade do gost#87 estendida ao nome do objeto).

2. **Destino da chave estável `pratilera/<app>.apk` (continuar escrevendo vs parar):**
   - *Alternativa descartada:* continuar escrevendo a chave estável como cópia "latest".
     Reintroduz o hazard (quem consome a URL estável volta a receber binário velho do
     cache) e duplica o armazenamento a cada publicação.
   - *Escolha adotada:* **a entrega para de escrever a chave estável**. O resolvedor de
     "latest" é o índice (`index-v1.json`), que é o contrato que os clientes F-Droid já
     consomem. Os objetos estáveis já existentes no bucket ficam intocados — removê-los
     é a operação de remoção do **#69**, não desta entrega.

3. **Retenção dos binários versionados órfãos (limpar na entrega vs delegar):**
   - *Alternativa descartada:* a entrega apagar a versão anterior ao publicar a nova.
     Mistura entrega com retenção e apaga o caminho de rollback; a retenção da Pratilera
     já tem dono desenhado.
   - *Escolha adotada:* **nenhuma limpeza neste ticket**. Cada publicação órfã a anterior
     no bucket; a política de retenção (atual + anterior, ou só a atual) e a varredura
     são da operação de remoção do **#69**. Dependência registrada, não executada aqui.

4. **TTL de cache dos arquivos do índice (versionar o nome vs `Cache-Control` na gravação):**
   - *Alternativa descartada:* versionar também o nome do índice. O protocolo F-Droid
     busca `index-v1.json`/`index-v1.jar` em endereço fixo derivado do `repo.address` —
     o nome do índice é estável por protocolo, não por descuido.
   - *Escolha adotada:* **a entrega grava o índice com cabeçalho de revalidação** —
     `Cache-Control: no-cache, max-age=0, must-revalidate` nos PUTs de
     `index-v1.json` e `index-v1.jar`, para o json e o jar não chegarem ao cliente de
     gerações diferentes do cache. Simetricamente, o binário versionado é gravado com
     `Cache-Control: public, max-age=31536000, immutable`, porque a URL dele é única por
     versão e nunca muda de conteúdo. O cabeçalho entra na assinatura SigV4 da requisição
     (header assinado), via extensão de `sign_r2_request`/`r2_put_object` em
     `src/cd/r2.rs`; quem grava sem `Cache-Control` (demais chamadores) segue idêntico.

5. **Superfícies com link direto pro nome fixo (ex.: vitrine da Banca):**
   - *Escolha adotada:* link direto pro binário deixa de ser contrato. Superfícies devem
     apontar pro índice ou pra página do app na Pratilera, nunca pro arquivo. Essas
     superfícies moram fora deste repo; a entrega não cria redirecionamento (o bucket é
     storage, não servidor dinâmico). O aviso fica registrado no laudo do ticket.

## Critérios de Aceite

- `pratilera_r2_apk_keys("lauda", "0.6.0-dev.316+20261219.09c8663")` retorna
  `["pratilera/lauda-0.6.0-dev.316+20261219.09c8663.apk"]`; duas versões distintas do
  mesmo app produzem chaves distintas.
- `pratilera_apk_filename(app, versao)` retorna `<app>-<versao>.apk`, e é esse nome que
  `deliver_mobile_from_gambi` retorna e grava como `apkName` no índice.
- A assinatura SigV4 com `Cache-Control` inclui `cache-control` nos headers assinados;
  sem `Cache-Control`, a assinatura permanece a mesma de hoje.
- Publicada uma versão nova de um app com a anterior ainda em cache na CDN, o Droid-ify
  atualiza sem erro de integridade; o índice referencia o binário versionado e o hash
  confere na URL pública (aceite de ponta, provado na primeira entrega real do Kombinat
  novo — o deploy do binário no servidor é peça fora deste repo).
