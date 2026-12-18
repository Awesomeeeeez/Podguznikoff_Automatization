-- Add migration script here
DROP TABLE IF EXISTS cards;
CREATE TABLE cards (
    id SERIAL PRIMARY KEY,
    article INTEGER NOT NULL,
    marketplace VARCHAR(20) NOT NULL,
    title TEXT,
    brand TEXT,
    description TEXT,

    UNIQUE (article, marketplace)
);