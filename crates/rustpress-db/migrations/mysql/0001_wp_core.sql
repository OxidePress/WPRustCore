-- WPRustCore MySQL/MariaDB schema (WP-compatible core tables)

CREATE TABLE IF NOT EXISTS wp_users (
    id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    user_login VARCHAR(60) NOT NULL DEFAULT '',
    user_pass VARCHAR(255) NOT NULL DEFAULT '',
    user_nicename VARCHAR(50) NOT NULL DEFAULT '',
    user_email VARCHAR(100) NOT NULL DEFAULT '',
    user_registered DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    user_status INT NOT NULL DEFAULT 0,
    display_name VARCHAR(250) NOT NULL DEFAULT '',
    PRIMARY KEY (id),
    UNIQUE KEY uq_wp_users_login (user_login),
    UNIQUE KEY uq_wp_users_email (user_email),
    KEY idx_wp_users_nicename (user_nicename)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS wp_posts (
    id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    post_author BIGINT UNSIGNED NOT NULL,
    post_date_gmt DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    post_modified_gmt DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    post_title TEXT NOT NULL,
    post_content LONGTEXT NOT NULL,
    post_excerpt TEXT NOT NULL,
    post_status VARCHAR(20) NOT NULL DEFAULT 'draft',
    post_type VARCHAR(20) NOT NULL DEFAULT 'post',
    post_name VARCHAR(200) NOT NULL DEFAULT '',
    post_parent BIGINT UNSIGNED NULL,
    guid VARCHAR(255) NOT NULL DEFAULT '',
    menu_order INT NOT NULL DEFAULT 0,
    comment_status VARCHAR(20) NOT NULL DEFAULT 'open',
    ping_status VARCHAR(20) NOT NULL DEFAULT 'open',
    comment_count BIGINT NOT NULL DEFAULT 0,
    PRIMARY KEY (id),
    KEY idx_wp_posts_type_status_date (post_type, post_status, post_date_gmt),
    KEY idx_wp_posts_author (post_author),
    KEY idx_wp_posts_name (post_name(191)),
    KEY idx_wp_posts_parent (post_parent),
    CONSTRAINT fk_wp_posts_author FOREIGN KEY (post_author) REFERENCES wp_users(id),
    CONSTRAINT fk_wp_posts_parent FOREIGN KEY (post_parent) REFERENCES wp_posts(id) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS wp_postmeta (
    meta_id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    post_id BIGINT UNSIGNED NOT NULL,
    meta_key VARCHAR(255) NULL,
    meta_value LONGTEXT NULL,
    PRIMARY KEY (meta_id),
    KEY idx_wp_postmeta_post_id (post_id),
    KEY idx_wp_postmeta_key (meta_key(191)),
    KEY idx_wp_postmeta_post_key (post_id, meta_key(191)),
    CONSTRAINT fk_wp_postmeta_post FOREIGN KEY (post_id) REFERENCES wp_posts(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS wp_terms (
    term_id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    name VARCHAR(200) NOT NULL DEFAULT '',
    slug VARCHAR(200) NOT NULL DEFAULT '',
    term_group BIGINT NOT NULL DEFAULT 0,
    PRIMARY KEY (term_id),
    KEY idx_wp_terms_slug (slug(191)),
    KEY idx_wp_terms_name (name(191))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS wp_term_taxonomy (
    term_taxonomy_id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    term_id BIGINT UNSIGNED NOT NULL,
    taxonomy VARCHAR(32) NOT NULL DEFAULT '',
    description LONGTEXT NOT NULL,
    parent BIGINT UNSIGNED NOT NULL DEFAULT 0,
    count BIGINT NOT NULL DEFAULT 0,
    PRIMARY KEY (term_taxonomy_id),
    UNIQUE KEY uq_wp_term_taxonomy (term_id, taxonomy),
    KEY idx_wp_term_taxonomy_taxonomy (taxonomy),
    CONSTRAINT fk_wp_term_taxonomy_term FOREIGN KEY (term_id) REFERENCES wp_terms(term_id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS wp_term_relationships (
    object_id BIGINT UNSIGNED NOT NULL,
    term_taxonomy_id BIGINT UNSIGNED NOT NULL,
    term_order INT NOT NULL DEFAULT 0,
    PRIMARY KEY (object_id, term_taxonomy_id),
    KEY idx_wp_term_relationships_tt (term_taxonomy_id),
    CONSTRAINT fk_wp_term_rel_post FOREIGN KEY (object_id) REFERENCES wp_posts(id) ON DELETE CASCADE,
    CONSTRAINT fk_wp_term_rel_tt FOREIGN KEY (term_taxonomy_id) REFERENCES wp_term_taxonomy(term_taxonomy_id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS wp_options (
    option_id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    option_name VARCHAR(191) NOT NULL,
    option_value LONGTEXT NOT NULL,
    autoload VARCHAR(20) NOT NULL DEFAULT 'yes',
    PRIMARY KEY (option_id),
    UNIQUE KEY uq_wp_options_name (option_name),
    KEY idx_wp_options_autoload (autoload)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
