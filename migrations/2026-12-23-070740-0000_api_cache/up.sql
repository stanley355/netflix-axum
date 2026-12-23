-- Your SQL goes here

CREATE TABLE api_caches (
    id SERIAL PRIMARY KEY,
    created_at TIMESTAMP NOT NULL DEFAULT NOW (),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW (),
    source VARCHAR NOT NULL, -- e.g. tmdb or anilist
    domain VARCHAR NOT NULL,
    path VARCHAR NOT NULL,
    query VARCHAR NOT NULL,
    url VARCHAR NOT NULL
);

SELECT
    diesel_manage_updated_at ('api_caches');
