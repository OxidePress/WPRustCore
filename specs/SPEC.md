# WPRustCore — SPEC (Fase 1 / Sprints 1-5 + slice S3.1)

## 1. Objetivo
Reescrever o núcleo do WordPress em Rust com foco em segurança, performance e compatibilidade de dados, mantendo uma superfície REST compatível com `/wp-json/wp/v2/` para front-ends headless.

- Codinome: **WPRustCore**
- Licença: **GPL-3.0-or-later** (compatibilidade com ecossistema WordPress)
- Status: base implementada (workspace compilável + testes por crate)

## 2. Stack (implementada/planejada)
- Rust (edition 2021), código idiomático, sem `unwrap()` em produção.
- Web: Axum + Tokio.
- Banco: SQLx (PostgreSQL e MySQL/MariaDB), esquema compatível com `wp_*`.
- Serialização: Serde / serde_json.
- Templates SSR: MiniJinja.
- Hooks/plugins: traits + Event Dispatcher async (hooks) e runtime Wasmtime para plugins WASM.
- Auth: JWT HS256; senhas novas Argon2id; compatibilidade de migração com phpass legado (`$P$/$H$`) e MD5 legado.

## 3. Arquitetura
Hexagonal/Clean Architecture:

```text
rustpress-api (Axum, DTOs, auth, rotas REST/SSR)
        |
        v
rustpress-core (domínio, erros, ports/traits, use-cases futuros)
   ^         ^
   |         |
rustpress-hooks  rustpress-db (SQLx repos, mappings, migrations PG/MySQL)
        \       /
         \     /
      adapters WP schema (wp_posts/wp_postmeta/wp_users/wp_terms/wp_options...)
```

Decisões:
- `core` não depende de Axum/SQLx.
- Repositórios definidos por traits (`PostRepository`, `UserRepository`, etc.).
- Mapeamento de schema WP legado na camada DB; domínio usa tipos fortes (`PostId`, `UserId`, enums).
- Hooks: actions (side-effect) e filters (pipeline) async, thread-safe, falha isolada por handler.
- N+1 de `wp_postmeta` evitado por agregação/batch.

## 4. Estrutura do workspace

```text
WPRustCore/
  Cargo.toml
  .gitignore
  specs/SPEC.md
  AGENTS.md
  README.md
  crates/
    rustpress-core/      # domínio + ports
    rustpress-hooks/     # actions/filters async
    rustpress-db/        # SQLx, migrations, repos
    rustpress-theme/     # MiniJinja SSR
    rustpress-wasm/      # runtime Wasmtime
    rustpress-api/       # Axum REST + SSR + auth
```

## 5. Implementação realizada

### Sprint 1 — Fundação + Domínio + Hooks
- Workspace Cargo (`resolver=2`) com crates `rustpress-core`, `rustpress-hooks`, `rustpress-db`, `rustpress-api`; `license = "GPL-3.0-or-later"`.
- `rustpress-core`:
  - Entidades: `Post`, `PostMeta`, `User`, `Role/Capability`, `Term`, `TermTaxonomy`, `TermAssignment`.
  - IDs newtype: `PostId`, `UserId`, `TermId`, `TermTaxonomyId`, `CommentId`.
  - Enums com fallback para valores customizados de plugins WP (`PostStatus`, `PostType`, `CommentStatus`, `PingStatus`).
  - `DomainError` (`thiserror`).
  - Ports async (`PostRepository`, `PostMetaRepository`, `UserRepository`, `TermRepository`, `OptionRepository`).
- `rustpress-hooks`:
  - `HookRegistry` (`Arc<RwLock<...>>`, Tokio).
  - Typed hook keys (`HookKey`/`ActionKey`/`FilterKey`) para evitar mismatch de tipo.
  - `add_action`/`do_action`, `add_filter`/`apply_filters` com prioridade + ordem de inserção.
  - Lock não é mantido através de `.await`.
  - Falha de handler isolada (log; filter mantém valor anterior).
- Testes: 2 unitários de domínio + 3 testes de hooks (ordem de prioridade, action payload, filter com falha).

### Sprint 2 — Camada de dados (SQLx)
- `DbPool` (Postgres/MySQL) selecionado por `DATABASE_URL`.
- Migrations embutidas:
  - `crates/rustpress-db/migrations/postgres/0001_wp_core.sql`
  - `crates/rustpress-db/migrations/mysql/0001_wp_core.sql`
  - Tabelas: `wp_users`, `wp_posts`, `wp_postmeta`, `wp_terms`, `wp_term_taxonomy`, `wp_term_relationships`, `wp_options`.
  - Índices para consultas comuns (`post_type/status/date`, `post_author`, `post_name`, `postmeta(post_id)`, `postmeta(post_id,meta_key)`, etc.).
- Mapeamentos row<->domínio (`post`, `user`, `term`), preservando status/type custom e meta string/PHP-serialized (fallback JSON).
- `SqlxPostRepository`:
  - PG `find_by_id`: 1 query com `LEFT JOIN wp_postmeta` + `jsonb_agg(... ) FILTER (...)` (sem N+1).
  - `list`: 1 query de posts + 1 query batelada de meta (`ANY($1)` / `IN (...)`) quando `include_meta=true`.
  - MySQL: batch de meta (sem N+1 por post; find_by_id usa 2 queries por robustez).
- `SqlxUserRepository`: lookup por id/login/email; atualização de hash de senha.
- `DbError` mapeado para `DomainError`.
- Testes: parsing/mapeamento meta, status/type, split de statements MySQL.

### Sprint 3 — API REST + Autenticação
- `rustpress-api` (Axum):
  - `GET /healthz`
  - `GET /wp-json/wp/v2/posts` (filtros `page`, `per_page`, `status`, `type`, `author`, `include_meta`)
  - `GET /wp-json/wp/v2/posts/:id`
  - `POST /wp-json/wp/v2/posts` (Bearer JWT + capability)
  - `POST /wp-json/wp/v2/auth/token` (login)
  - `GET /wp-json/wp/v2/users/me` (Bearer JWT)
- Auth:
  - JWT HS256 (`sub`, `login`, `iat`, `exp`) via `RUSTPRESS_JWT_SECRET`/TTL.
  - Verificação de senha Argon2id + phpass legado (`$P$/$H$`) + MD5 legado.
  - `needs_rehash` para migração transparente.
- DTOs WP-like (`title.rendered`, `content.rendered`, etc.), erros JSON.
- Bootstrap: conecta DB por `DATABASE_URL`, roda migrations, sobe em `0.0.0.0:8080`.

### Sprint 4 — Motor de temas (SSR)
- `rustpress-theme` (MiniJinja, auto-escape HTML):
  - `ThemeEngine` com templates builtin ou diretório (`RUSTPRESS_THEME_DIR`).
  - Contexto: `SiteContext`, `PostView`, `TemplateContext`.
  - Templates builtin: `base.html`, `index.html`, `single.html`, `404.html`.
  - Conteúdo renderizado como HTML confiável (`|safe`); título/trechos escapados.
- Rotas SSR:
  - `GET /` lista posts publicados.
  - `GET /posts/:id` renderiza post publicado; ausente/não-publicado retorna 404 renderizado.
- Testes: render index/single/404 e escape de XSS no título.

### Sprint 5 — Extensibilidade (WASM/Wasmtime)
- `rustpress-wasm`:
  - ABI v1: `memory`, `alloc`, `dealloc` (opcional), `plugin_name/plugin_name_len`, `on_filter(ptr,len)->i64`.
  - `WasmPlugin::load/load_bytes`, `PluginRuntime::load_dir()` (`*.wasm`).
  - Sandbox padrão sem host functions/WASI expostas.
  - `apply_filter_chain()` isola falhas (mantém valor anterior).
- Integração na API:
  - `RUSTPRESS_PLUGINS_DIR` (default `./plugins`) carregado no boot.
  - Filtros aplicados em `the_title`/`the_content` (list/get/create).
- Testes: plugin WAT real (uppercase) carrega e transforma conteúdo.

### Slice adicional S3.1 (hardening funcional)
- Rehash-on-login: hash legado migrado para Argon2id e persistido via `UserRepository::update_password_hash`.
- Visibilidade REST: anônimo só vê `publish`; `status` não-publicado exige auth; draft oculto retorna 404.
- `authenticate_optional` para distinguir ausência de credencial vs credencial inválida.
- Hook nativo wired: `do_action("save_post", post_id)` após criação.
- Endpoint `users/me` + enforcement de capability `edit_posts` no create (403 quando insuficiente).
- Testes HTTP (Axum `oneshot` + mocks): listagem pública, bloqueio draft, login+rehash, create com auth/capability, `users/me`.

## 6. Validação executada
- `cargo test -p rustpress-core -p rustpress-hooks` ✅
- `cargo test -p rustpress-db` ✅
- `cargo test -p rustpress-api` / `--bin rustpress-api` ✅ (inclui testes HTTP)
- `cargo test -p rustpress-theme` ✅
- `cargo test -p rustpress-wasm` ✅
- `cargo test --workspace` ✅ (execução anterior completa)
- Observação operacional: ambiente com disco apertado (`/home` ~98-99%); validar por crate com `CARGO_INCREMENTAL=0` e limpar artefatos quando necessário.

## 7. Limitações conhecidas / próximos passos
- Roles/capabilities reais do WP (`wp_usermeta`, `wp_capabilities`) ainda não carregadas; capability atual é baseline por role/user.
- Sem sessões/cookies/refresh token; JWT apenas bearer simples.
- Sem rehash persistente em fluxo além de login (ok) e sem política de rotação de segredo.
- SSR: `content` é tratado como HTML confiável (`|safe`) — falta pipeline de sanitização.
- REST ainda não tem paridade completa com WP (campos/endpoints/taxonomias/media/comments/settings).
- Plugins WASM: ABI v1 apenas filtro string; sem WASI/capabilities por plugin, hot-reload, assinatura, versionamento de ABI.
- Faltam testes de integração reais com PostgreSQL/MySQL (testcontainers) e CI matrix.
- Faltam `sqlx prepare`/offline, observabilidade (métricas/tracing estruturado), hardening de configuração.
