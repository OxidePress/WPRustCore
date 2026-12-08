# WPRustCore

Reescrita experimental do núcleo do WordPress em **Rust**, com foco em segurança, performance e compatibilidade de dados.

> Status: base das Sprints 1–5 implementada (domínio, hooks, DB SQLx, API Axum, SSR MiniJinja, plugins Wasm/Wasmtime) + hardening S3.1.

## O que já existe

- Workspace Rust (Cargo) com crates:
  - `rustpress-core` — domínio (`Post/User/Term/Meta`), IDs tipados, erros e ports.
  - `rustpress-hooks` — actions/filters async com hook keys tipadas.
  - `rustpress-db` — SQLx (PostgreSQL/MySQL), migrations `wp_*`, repositórios.
  - `rustpress-theme` — SSR com MiniJinja (templates builtin ou diretório).
  - `rustpress-wasm` — runtime Wasmtime para plugins `.wasm` (ABI v1).
  - `rustpress-api` — API REST `/wp-json/wp/v2/*`, auth JWT, SSR.
- Compatibilidade de schema WP inicial (`wp_users`, `wp_posts`, `wp_postmeta`, `wp_terms`, `wp_term_taxonomy`, `wp_term_relationships`, `wp_options`).
- Anti-N+1 para meta de posts (agregação/batch).
- Auth: Argon2id para hashes novos + verificação de phpass/MD5 legado + rehash transparente no login.
- SSR: `/` e `/posts/:id` (404 para post ausente/não-publicado).

## Endpoints principais

- `GET /healthz`
- `GET /wp-json/wp/v2/posts`
- `GET /wp-json/wp/v2/posts/:id`
- `POST /wp-json/wp/v2/posts` (Bearer JWT + capability `edit_posts`)
- `POST /wp-json/wp/v2/auth/token`
- `GET /wp-json/wp/v2/users/me` (Bearer JWT)
- `GET /` (SSR)
- `GET /posts/:id` (SSR)

## Requisitos

- Rust stable (workspace usa edition 2021)
- PostgreSQL ou MySQL/MariaDB

## Como rodar

```bash
# exemplo Postgres
export DATABASE_URL="postgres://postgres:postgres@localhost:5432/rustpress"
export RUSTPRESS_JWT_SECRET="change-me"
cargo run -p rustpress-api
```

API sobe em `http://0.0.0.0:8080`.

## Exemplo: subir um blog

O WPRustCore pode ser usado de duas formas com o **mesmo binário + banco**:

- **SSR embutido**: acessa `/` e `/posts/:id` (HTML renderizado pelo MiniJinja).
- **Headless**: um frontend (Next.js/Astro/etc.) consome `/wp-json/wp/v2/*`.

### 1) Subir o banco (PostgreSQL)

```bash
docker run --name wprustcore-db \
  -e POSTGRES_PASSWORD=postgres \
  -e POSTGRES_DB=rustpress \
  -p 5432:5432 -d postgres:16
```

> MySQL/MariaDB também é suportado (`DATABASE_URL=mysql://...`).

### 2) Iniciar o WPRustCore

```bash
export DATABASE_URL="postgres://postgres:postgres@localhost:5432/rustpress"
export RUSTPRESS_JWT_SECRET="troque-este-segredo"
export RUSTPRESS_SITE_NAME="Meu Blog"
export RUSTPRESS_SITE_DESCRIPTION="Blog rodando com WPRustCore"
export RUSTPRESS_SITE_URL="http://localhost:8080"

cargo run -p rustpress-api
```

No boot a API conecta no banco e executa as migrations (`wp_*`).

### 3) Criar um usuário inicial (SQL)

O endpoint de login valida o hash no banco. Gere um hash Argon2id e insira o usuário:

```bash
# gera hash Argon2id (Python; requer: pip install argon2-cffi)
HASH=$(python3 -c "from argon2 import PasswordHasher; print(PasswordHasher().hash('senha-forte'))")

psql "postgres://postgres:postgres@localhost:5432/rustpress" -c \
  "INSERT INTO wp_users (user_login, user_pass, user_nicename, user_email, display_name)
   VALUES ('admin', '$HASH', 'admin', 'admin@example.com', 'Admin');"
```

> Alternativa: inserir um hash `phpass` (`$P$...`) de instalação WP legada — o login aceita e faz rehash automático para Argon2id.

### 4) Autenticar e obter token

```bash
curl -s http://localhost:8080/wp-json/wp/v2/auth/token \
  -H 'Content-Type: application/json' \
  -d '{"username":"admin","password":"senha-forte"}'
# => {"token":"...","token_type":"Bearer","user_id":1,...}
```

### 5) Publicar um post

```bash
TOKEN="<cole-o-token-aqui>"

curl -s http://localhost:8080/wp-json/wp/v2/posts \
  -H "Authorization: Bearer $TOKEN" \
  -H 'Content-Type: application/json' \
  -d '{
    "title": "Olá, WPRustCore",
    "content": "<p>Meu primeiro post.</p>",
    "status": "publish",
    "type": "post",
    "slug": "ola-wprustcore"
  }'
```

### 6) Ver o blog

- SSR (embutido): abra `http://localhost:8080/` e `http://localhost:8080/posts/1`
- API (headless): consuma `GET http://localhost:8080/wp-json/wp/v2/posts`

Exemplo com frontend externo:

```js
const posts = await fetch("http://localhost:8080/wp-json/wp/v2/posts").then(r => r.json());
console.log(posts[0].title.rendered);
```

### 7) (Opcional) Plugin WASM

Coloque arquivos `.wasm` em `./plugins` (ou no caminho de `RUSTPRESS_PLUGINS_DIR`). O runtime carrega no boot e aplica os filtros `the_title`/`the_content` sem recompilar o binário.

### Variáveis de ambiente

- `DATABASE_URL` — `postgres://...` ou `mysql://...`
- `RUSTPRESS_JWT_SECRET` — segredo JWT (default dev inseguro; troque em produção)
- `RUSTPRESS_JWT_TTL_MINUTES` — TTL do token (default 1440)
- `RUSTPRESS_THEME_DIR` — diretório de templates (opcional)
- `RUSTPRESS_PLUGINS_DIR` — diretório de plugins `.wasm` (default `./plugins`)
- `RUSTPRESS_SITE_NAME` / `RUSTPRESS_SITE_DESCRIPTION` / `RUSTPRESS_SITE_URL`

## Testes

```bash
# completo
cargo test --workspace

# por fatia (recomendado em disco apertado)
CARGO_INCREMENTAL=0 cargo test -p rustpress-core
CARGO_INCREMENTAL=0 cargo test -p rustpress-hooks
CARGO_INCREMENTAL=0 cargo test -p rustpress-db
CARGO_INCREMENTAL=0 cargo test -p rustpress-theme
CARGO_INCREMENTAL=0 cargo test -p rustpress-wasm
CARGO_INCREMENTAL=0 cargo test -p rustpress-api --bin rustpress-api
```

## Arquitetura (resumo)

```text
Axum API/SSR  ->  core ports  ->  SQLx repos (PG/MySQL)
     |                 ^
     +-> hooks/plugins-+
```

- Domínio isolado de framework/DB.
- Hooks async com isolamento de falhas.
- Plugins WASM carregados em runtime (sem recompilar).

## Limitações atuais

- Não é um drop-in completo do WordPress (paridade REST/paridade de plugins PHP ainda parcial).
- Roles/capabilities reais de `wp_usermeta` ainda não são carregadas (baseline por role).
- Sem sessões/cookies/refresh token.
- Conteúdo SSR renderizado com `|safe` (exige pipeline de sanitização).
- ABI de plugins WASM é v1 mínima (filtro de string).

## Documentação

- Especificação/estado: [`specs/SPEC.md`](specs/SPEC.md)
- Guia para agentes: [`AGENTS.md`](AGENTS.md)

## Licença

GPL-3.0-or-later.
