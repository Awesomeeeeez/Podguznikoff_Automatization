-- Add migration script here
DROP TABLE IF EXISTS wb_cards;
CREATE TABLE wb_cards (
    id SERIAL PRIMARY KEY,
    article TEXT NOT NULL UNIQUE,
    product_id BIGINT NOT NULL UNIQUE,
    title TEXT,
    brand TEXT,
    description TEXT,
    updated_description BOOLEAN NOT NULL DEFAULT false
);

CREATE TABLE IF NOT EXISTS description_backup_wb (
    product_id BIGINT PRIMARY KEY,
    article TEXT NOT NULL,
    description TEXT,
    saved_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

DROP TABLE IF EXISTS ozon_cards;
CREATE TABLE ozon_cards (
    id SERIAL PRIMARY KEY,
    article TEXT NOT NULL UNIQUE,
    product_id BIGINT NOT NULL UNIQUE,
    title TEXT,
    brand TEXT,
    description TEXT
);

DROP TABLE IF EXISTS ym_cards;
CREATE TABLE ym_cards (
    id SERIAL PRIMARY KEY,
    article TEXT NOT NULL UNIQUE,
    product_id BIGINT NOT NULL UNIQUE,
    title TEXT,
    brand TEXT,
    description TEXT
);

DROP TABLE IF EXISTS questions_status;
CREATE TABLE questions_status (
    id TEXT PRIMARY KEY,
    marketplace TEXT NOT NULL,
    article TEXT NOT NULL,
    product_id BIGINT NOT NULL UNIQUE,
    question TEXT NOT NULL,
    answer BOOLEAN NOT NULL
);