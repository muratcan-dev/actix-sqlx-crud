-- Add migration script here
CREATE TABLE items (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL
);
