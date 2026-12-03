CREATE TABLE IF NOT EXISTS users (
    id bigserial PRIMARY KEY,
    name varchar(255) NOT NULL,
    email varchar(255) NOT NULL UNIQUE,
    email_verified_at timestamp NULL,
    password varchar(255) NOT NULL,
    remember_token varchar(100) NULL,
    created_at timestamp NULL,
    updated_at timestamp NULL
);

CREATE TABLE IF NOT EXISTS personal_access_tokens (
    id bigserial PRIMARY KEY,
    tokenable_type varchar(255) NOT NULL,
    tokenable_id bigint NOT NULL,
    name text NOT NULL,
    token varchar(64) NOT NULL UNIQUE,
    abilities text NULL,
    last_used_at timestamp NULL,
    expires_at timestamp NULL,
    created_at timestamp NULL,
    updated_at timestamp NULL
);

CREATE TABLE IF NOT EXISTS worlds (
    id bigserial PRIMARY KEY,
    name varchar(255) NOT NULL,
    slug varchar(255) NOT NULL UNIQUE,
    base_genre varchar(255) NULL,
    current_genre varchar(255) NULL,
    axiom json NULL,
    world_seed json NULL,
    origin varchar(255) NULL,
    is_autonomic boolean NOT NULL DEFAULT false,
    global_tick bigint NOT NULL DEFAULT 0,
    created_at timestamp NULL,
    updated_at timestamp NULL
);

CREATE TABLE IF NOT EXISTS universes (
    id bigserial PRIMARY KEY,
    world_id bigint NOT NULL,
    parent_universe_id bigint NULL,
    name varchar(255) NULL,
    status varchar(32) NOT NULL DEFAULT 'active',
    current_tick bigint NOT NULL DEFAULT 0,
    epoch integer NOT NULL DEFAULT 1,
    entropy double precision NOT NULL DEFAULT 0,
    structural_coherence double precision NOT NULL DEFAULT 0,
    state_vector json NULL,
    axioms json NULL,
    kernel_genome json NULL,
    seed bigint NOT NULL DEFAULT 1,
    forked_at_tick bigint NULL,
    created_at timestamp NULL,
    updated_at timestamp NULL
);

CREATE TABLE IF NOT EXISTS universe_snapshots (
    id bigserial PRIMARY KEY,
    universe_id bigint NOT NULL,
    tick bigint NOT NULL,
    schema_version smallint NOT NULL DEFAULT 1,
    state_vector json NOT NULL DEFAULT '{}',
    entropy numeric(10,6) NULL,
    stability_index numeric(10,6) NULL,
    metrics json NULL,
    created_at timestamp NULL,
    updated_at timestamp NULL,
    UNIQUE (universe_id, tick)
);

CREATE TABLE IF NOT EXISTS ai_settings (
    id bigserial PRIMARY KEY,
    key varchar(255) NOT NULL UNIQUE,
    value text NULL,
    "group" varchar(255) NOT NULL DEFAULT 'general',
    description varchar(255) NULL,
    is_secret boolean NOT NULL DEFAULT false,
    created_at timestamp NULL,
    updated_at timestamp NULL
);

CREATE TABLE IF NOT EXISTS actors (
    id bigserial PRIMARY KEY,
    universe_id bigint NOT NULL,
    name varchar(255) NOT NULL,
    archetype varchar(255) NOT NULL,
    traits json NOT NULL,
    metrics json NULL,
    is_alive boolean NOT NULL DEFAULT true,
    created_at timestamp NULL,
    updated_at timestamp NULL
);

CREATE TABLE IF NOT EXISTS institutional_entities (
    id bigserial PRIMARY KEY,
    universe_id bigint NOT NULL,
    name varchar(255) NOT NULL,
    entity_type varchar(64) NOT NULL,
    ideology_vector json NULL,
    org_capacity double precision NOT NULL DEFAULT 1,
    institutional_memory double precision NOT NULL DEFAULT 1,
    legitimacy double precision NOT NULL DEFAULT 1,
    influence_map json NULL,
    spawned_at_tick integer NOT NULL DEFAULT 0,
    collapsed_at_tick integer NULL,
    created_at timestamp NULL,
    updated_at timestamp NULL
);

CREATE TABLE IF NOT EXISTS myth_scars (
    id bigserial PRIMARY KEY,
    universe_id bigint NOT NULL,
    resolved_at_tick bigint NULL
);
