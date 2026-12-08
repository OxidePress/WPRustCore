# AGENTS.md — WPRustCore

## Visão geral
WPRustCore é uma reescrita do núcleo do WordPress em Rust (GPL-3.0-or-later), com foco em segurança, performance e compatibilidade de schema/dados WP.

## Workspace
- `crates/rustpress-core`: domínio (entidades, IDs, erros, ports/traits). Sem dependência de Axum/SQLx.
- `crates/rustpress-hooks`: actions/filters async (typed hook keys, registry thread-safe).
- `crates/rustpress-db`: pool SQLx PG/MySQL, migrations, mappings row<->domínio, repositórios.
- `crates/rustpress-theme`: renderização SSR com MiniJinja (templates builtin/FS).
- `crates/rustpress-wasm`: runtime Wasmtime para plugins `.wasm` (ABI v1 de filtro).
- `crates/rustpress-api`: API Axum (`/wp-json/wp/v2/*`), auth JWT, SSR.
- `specs/SPEC.md`: especificação/estado da implementação.

## Comandos
```bash
# validar tudo
cargo test --workspace

# validação por fatia 
CARGO_INCREMENTAL=0 cargo test -p rustpress-core
CARGO_INCREMENTAL=0 cargo test -p rustpress-hooks
CARGO_INCREMENTAL=0 cargo test -p rustpress-db
CARGO_INCREMENTAL=0 cargo test -p rustpress-theme
CARGO_INCREMENTAL=0 cargo test -p rustpress-wasm
CARGO_INCREMENTAL=0 cargo test -p rustpress-api --bin rustpress-api

# checks/lint
cargo check --workspace
cargo fmt --all
cargo clippy --workspace -- -D warnings

# rodar API
DATABASE_URL=postgres://postgres:postgres@localhost:5432/rustpress cargo run -p rustpress-api
```

## Convenções
- Não usar `unwrap()`/`expect()` em código de produção (ok em testes).
- Erros: `thiserror` no domínio/infra, `anyhow` no bootstrap/binários.
- Manter `rustpress-core` livre de detalhes de web/DB.
- SQL deve ser compatível com PostgreSQL e MySQL/MariaDB (ver `DbPool`/repos).
- Evitar N+1 em `wp_postmeta`: usar agregação/batch (padrão já adotado).
- Hooks: não segurar lock através de `.await`; falha de handler não deve derrubar request.
- API: manter compatibilidade de shape WP quando possível (`title.rendered`, etc.).

## Variáveis de ambiente
- `DATABASE_URL` (`postgres://...` ou `mysql://...`)
- `RUSTPRESS_JWT_SECRET`, `RUSTPRESS_JWT_TTL_MINUTES`
- `RUSTPRESS_THEME_DIR` (opcional; usa templates builtin se ausente)
- `RUSTPRESS_PLUGINS_DIR` (default `./plugins`)
- `RUSTPRESS_SITE_NAME`, `RUSTPRESS_SITE_DESCRIPTION`, `RUSTPRESS_SITE_URL`

## Notas de segurança
- Hash de senha novo: Argon2id; login aceita phpass/MD5 legado e faz rehash transparente.
- Não logar segredos/tokens/senhas.
- Conteúdo SSR é renderizado com `|safe` no template (considerar sanitização no pipeline).
