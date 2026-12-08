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
