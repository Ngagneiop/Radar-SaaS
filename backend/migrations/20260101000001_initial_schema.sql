-- NicheRadar Initial PostgreSQL Schema
-- All queries in the application are strictly parameterized via SQLx.

CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

CREATE TABLE IF NOT EXISTS organizations (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL,
    plan TEXT NOT NULL DEFAULT 'pro',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS users (
    id UUID PRIMARY KEY,
    org_id UUID NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
    email TEXT NOT NULL UNIQUE,
    full_name TEXT NOT NULL,
    password_hash TEXT NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('owner', 'analyst', 'viewer')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_users_org_id ON users(org_id);
CREATE INDEX IF NOT EXISTS idx_users_email ON users(email);

CREATE TABLE IF NOT EXISTS niches (
    id UUID PRIMARY KEY,
    org_id UUID NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
    slug TEXT NOT NULL,
    name TEXT NOT NULL,
    category TEXT NOT NULL,
    tagline TEXT NOT NULL,
    description TEXT NOT NULL,
    target_persona TEXT NOT NULL,
    -- Core scoring inputs (0..100 normalized sub-scores & raw signals)
    competition_weakness_score SMALLINT NOT NULL CHECK (competition_weakness_score BETWEEN 0 AND 100),
    willingness_to_pay_score SMALLINT NOT NULL CHECK (willingness_to_pay_score BETWEEN 0 AND 100),
    retention_score SMALLINT NOT NULL CHECK (retention_score BETWEEN 0 AND 100),
    -- Structured analytical datasets stored as validated JSONB
    time_series JSONB NOT NULL,
    pricing_matrix JSONB NOT NULL,
    geo_metrics JSONB NOT NULL,
    competitors JSONB NOT NULL,
    weak_signals JSONB NOT NULL,
    mvp_plan JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (org_id, slug)
);

CREATE INDEX IF NOT EXISTS idx_niches_org_id ON niches(org_id);
CREATE INDEX IF NOT EXISTS idx_niches_category ON niches(category);
