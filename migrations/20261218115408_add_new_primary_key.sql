-- Add migration script here
DROP TABLE IF EXISTS cards;
CREATE TABLE cards (
    id INTEGER,
    article INTEGER,
    marketplace VARCHAR(20),
    title TEXT,
    brand TEXT,
    description TEXT,
    PRIMARY KEY (id, article)
);