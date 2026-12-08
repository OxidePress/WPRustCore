-- WPRustCore PostgreSQL schema (WP-compatible core tables)
-- Uses JSONB-friendly meta access patterns; meta is fetched via aggregation to avoid N+1.

CREATE TABLE IF NOT EXISTS wp_users (
    id BIGSERIAL PRIMARY KEY,
    user_login VARCHAR(60) NOT NULL DEFAULT '',
    user_pass VARCHAR(255) NOT NULL DEFAULT '',
    user_nicename VARCHAR(50) NOT NULL DEFAULT '',
    user_email VARCHAR(100) NOT NULL DEFAULT '',
    user_registered TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    user_status INTEGER NOT NULL DEFAULT 0,
    display_name VARCHAR(250) NOT NULL DEFAULT '',
    CONSTRAINT uq_wp_users_login UNIQUE (user_login),
    CONSTRAINT uq_wp_users_email UNIQUE (user_email)
);
CREATE INDEX IF NOT EXISTS idx_wp_users_nicename ON wp_users (user_nicename);

CREATE TABLE IF NOT EXISTS wp_posts (
    id BIGSERIAL PRIMARY KEY,
    post_author BIGINT NOT NULL REFERENCES wp_users(id),
    post_date_gmt TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    post_modified_gmt TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    post_title TEXT NOT NULL DEFAULT '',
    post_content TEXT NOT NULL DEFAULT '',
    post_excerpt TEXT NOT NULL DEFAULT '',
    post_status VARCHAR(20) NOT NULL DEFAULT 'draft',
    post_type VARCHAR(20) NOT NULL DEFAULT 'post',
    post_name VARCHAR(200) NOT NULL DEFAULT '',
    post_parent BIGINT NULL REFERENCES wp_posts(id) ON DELETE SET NULL,
    guid VARCHAR(255) NOT NULL DEFAULT '',
    menu_order INTEGER NOT NULL DEFAULT 0,
    comment_status VARCHAR(20) NOT NULL DEFAULT 'open',
    ping_status VARCHAR(20) NOT NULL DEFAULT 'open',
    comment_count BIGINT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_wp_posts_type_status_date ON wp_posts (post_type, post_status, post_date_gmt DESC);
CREATE INDEX IF NOT EXISTS idx_wp_posts_author ON wp_posts (post_author);
CREATE INDEX IF NOT EXISTS idx_wp_posts_name ON wp_posts (post_name);
CREATE INDEX IF NOT EXISTS idx_wp_posts_parent ON wp_posts (post_parent);

CREATE TABLE IF NOT EXISTS wp_postmeta (
    meta_id BIGSERIAL PRIMARY KEY,
    post_id BIGINT NOT NULL REFERENCES wp_posts(id) ON DELETE CASCADE,
    meta_key VARCHAR(255) NULL,
    meta_value TEXT NULL
);
CREATE INDEX IF NOT EXISTS idx_wp_postmeta_post_id ON wp_postmeta (post_id);
CREATE INDEX IF NOT EXISTS idx_wp_postmeta_key ON wp_postmeta (meta_key);
-- Helps point-lookups and avoids full scans for common meta patterns.
CREATE INDEX IF NOT EXISTS idx_wp_postmeta_post_key ON wp_postmeta (post_id, meta_key);

CREATE TABLE IF NOT EXISTS wp_terms (
    term_id BIGSERIAL PRIMARY KEY,
    name VARCHAR(200) NOT NULL DEFAULT '',
    slug VARCHAR(200) NOT NULL DEFAULT '',
    term_group BIGINT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_wp_terms_slug ON wp_terms (slug);
CREATE INDEX IF NOT EXISTS idx_wp_terms_name ON wp_terms (name);

CREATE TABLE IF NOT EXISTS wp_term_taxonomy (
    term_taxonomy_id BIGSERIAL PRIMARY KEY,
    term_id BIGINT NOT NULL REFERENCES wp_terms(term_id) ON DELETE CASCADE,
    taxonomy VARCHAR(32) NOT NULL DEFAULT '',
    description TEXT NOT NULL DEFAULT '',
    parent BIGINT NOT NULL DEFAULT 0,
    count BIGINT NOT NULL DEFAULT 0,
    CONSTRAINT uq_wp_term_taxonomy UNIQUE (term_id, taxonomy)
);
CREATE INDEX IF NOT EXISTS idx_wp_term_taxonomy_taxonomy ON wp_term_taxonomy (taxonomy);

CREATE TABLE IF NOT EXISTS wp_term_relationships (
    object_id BIGINT NOT NULL REFERENCES wp_posts(id) ON DELETE CASCADE,
    term_taxonomy_id BIGINT NOT NULL REFERENCES wp_term_taxonomy(term_taxonomy_id) ON DELETE CASCADE,
    term_order INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (object_id, term_taxonomy_id)
);
CREATE INDEX IF NOT EXISTS idx_wp_term_relationships_tt ON wp_term_relationships (term_taxonomy_id);

CREATE TABLE IF NOT EXISTS wp_options (
    option_id BIGSERIAL PRIMARY KEY,
    option_name VARCHAR(191) NOT NULL,
    option_value TEXT NOT NULL DEFAULT '',
    autoload VARCHAR(20) NOT NULL DEFAULT 'yes',
    CONSTRAINT uq_wp_options_name UNIQUE (option_name)
);
CREATE INDEX IF NOT EXISTS idx_wp_options_autoload ON wp_options (autoload);
