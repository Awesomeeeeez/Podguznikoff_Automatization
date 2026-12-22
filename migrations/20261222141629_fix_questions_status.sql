-- Add migration script here
DROP TABLE IF EXISTS cards;
CREATE TABLE cards (
    id SERIAL PRIMARY KEY,
    nmID BIGINT NOT NULL,
    marketplace VARCHAR(20) NOT NULL,
    title TEXT,
    brand TEXT,
    description TEXT,

    UNIQUE (nmID, marketplace)
);

DROP TABLE IF EXISTS questions_status;
CREATE TABLE questions_status (
    id VARCHAR(20) PRIMARY KEY,
    item_nm_id BIGINT NOT NULL,
    answer BOOLEAN NOT NULL
);