# Kombinat

Gestor de Continuous Deployment (CD), Despacho de Artefatos para a Banca e Orquestrador em Cascata do Ecossistema Gosplan.

## 📋 Papel Arquitetural

O **Kombinat** é o motor autônomo responsável pela entrega contínua do ecossistema:
1. **Despacho Externo de Artefatos:** Consome binários efêmeros de staging da Gambi (`GET /api/v1/artifacts/pending-cd` via Gossnab), valida hashes SHA-256 e assinaturas, despacha para a Banca (Cloudflare R2) e Pratilera, e purga imediatamente os pacotes temporários na Gambi.
2. **Continuous Deployment de Stacks via SSH:** Dispara e monitora a atualização de serviços conteinerizados nos servidores (`obizero`, `obione`, `obitwo`) executando `docker compose pull && docker compose up -d` com verificação de healthcheck e rollback automático.
3. **Propagação em Cascata:** Propaga bumps de dependências a jusante (downstream) em resposta a novas releases no ecossistema.
4. **Isolamento de Segurança:** Opera exclusivamente confinado na rede privada local, atuando como cliente ativo unidirecional sem portas de escuta públicas.

## ⚙️ Arquitetura CLI & Execução

O Kombinat opera como uma ferramenta CLI especialista (`kn`) executada sob demanda diretamente pelo `gossnabd` ou manualmente pelo operador. Ele não executa como serviço de longa duração nem requer contêiner próprio, sendo integrado diretamente à imagem do Gossnab.

```bash
# Exibir diagnóstico e comandos disponíveis
kn --help
```

## 📋 Conformidade GOST

Este projeto adota a norma **[GOST](https://gost.2lp.in)** (Gosplan Standard for Technical Software) e o perfil **[Lilya](https://lilya.2lp.in)**.
- **Versão GOST:** `3.0.0`
- **Linguagens declaradas:** `rust`
- **Licença:** `GPL-3.0`

## 🚀 Como Iniciar

```bash
# Verificar conformidade
cccp check
```

## 📄 Licença

Distribuído sob a licença [GPL-3.0](./LICENSE).

---

Orgulhosamente produzido por uma [travesti latina](https://travesti.2lp.in/pt/) 🏳️‍⚧️ :)  
Kombinat • por [Lumen Pink](https://lumen.pink) • Brasil 🇧🇷 • [GPL-3.0](LICENSE)
