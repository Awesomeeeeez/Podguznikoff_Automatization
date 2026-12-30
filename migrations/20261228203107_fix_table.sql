-- Add migration script here
DROP TABLE IF EXISTS wb_cards;
CREATE TABLE wb_cards (
    id SERIAL PRIMARY KEY,
    article TEXT NOT NULL UNIQUE,
    product_id BIGINT NOT NULL UNIQUE,
    title TEXT,
    brand TEXT,
    description TEXT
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