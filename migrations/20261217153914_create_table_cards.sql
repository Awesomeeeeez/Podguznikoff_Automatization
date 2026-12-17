-- Add migration script here
DROP TABLE IF EXISTS cards;
CREATE TABLE cards (
    id SERIAL PRIMARY KEY,
    article INTEGER,
    marketplace VARCHAR(20),
    title TEXT,
    brand TEXT,
    description TEXT
);