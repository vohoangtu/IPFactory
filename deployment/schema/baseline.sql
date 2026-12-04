-- Baseline schema cho cài mới, tương đương 156 migration PHP.
-- Sinh bởi deployment/schema/export-php-schema.sh (pg_dump --schema-only sau artisan migrate).
-- Không chứa \\restrict vì token đó đổi mỗi lần dump.
--
-- PostgreSQL database dump
--


-- Dumped from database version 18.7 (Ubuntu 18.7-1.pgdg22.04+5)
-- Dumped by pg_dump version 18.7 (Ubuntu 18.7-1.pgdg26.04+5)

SET statement_timeout = 0;
SET lock_timeout = 0;
SET idle_in_transaction_session_timeout = 0;
SET transaction_timeout = 0;
SET client_encoding = 'UTF8';
SET standard_conforming_strings = on;
SELECT pg_catalog.set_config('search_path', '', false);
SET check_function_bodies = false;
SET xmloption = content;
SET client_min_messages = warning;
SET row_security = off;

--
-- Name: timescaledb; Type: EXTENSION; Schema: -; Owner: -
--

CREATE EXTENSION IF NOT EXISTS timescaledb WITH SCHEMA public;


--
-- Name: EXTENSION timescaledb; Type: COMMENT; Schema: -; Owner: -
--

COMMENT ON EXTENSION timescaledb IS 'Enables scalable inserts and complex queries for time-series data (Community Edition)';


--
-- Name: timescaledb_toolkit; Type: EXTENSION; Schema: -; Owner: -
--

CREATE EXTENSION IF NOT EXISTS timescaledb_toolkit WITH SCHEMA public;


--
-- Name: EXTENSION timescaledb_toolkit; Type: COMMENT; Schema: -; Owner: -
--

COMMENT ON EXTENSION timescaledb_toolkit IS 'Library of analytical hyperfunctions, time-series pipelining, and other SQL utilities';


--
-- Name: vector; Type: EXTENSION; Schema: -; Owner: -
--

CREATE EXTENSION IF NOT EXISTS vector WITH SCHEMA public;


--
-- Name: EXTENSION vector; Type: COMMENT; Schema: -; Owner: -
--

COMMENT ON EXTENSION vector IS 'vector data type and ivfflat and hnsw access methods';


SET default_tablespace = '';

SET default_table_access_method = heap;

--
-- Name: achievements; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.achievements (
    id bigint NOT NULL,
    code character varying(255) NOT NULL,
    name character varying(255) NOT NULL,
    description text,
    category character varying(255) NOT NULL,
    icon character varying(255),
    rarity character varying(255) DEFAULT 'common'::character varying NOT NULL,
    conditions json,
    sort_order smallint DEFAULT '0'::smallint NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    CONSTRAINT achievements_category_check CHECK (((category)::text = ANY ((ARRAY['discovery'::character varying, 'survival'::character varying, 'diplomacy'::character varying, 'myth'::character varying, 'epoch'::character varying, 'celebrity'::character varying])::text[]))),
    CONSTRAINT achievements_rarity_check CHECK (((rarity)::text = ANY ((ARRAY['common'::character varying, 'uncommon'::character varying, 'rare'::character varying, 'epic'::character varying, 'legendary'::character varying])::text[])))
);


--
-- Name: achievements_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.achievements_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: achievements_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.achievements_id_seq OWNED BY public.achievements.id;


--
-- Name: actor_achievements; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.actor_achievements (
    id bigint NOT NULL,
    achievement_id bigint NOT NULL,
    actor_id bigint NOT NULL,
    unlocked_at timestamp(0) without time zone,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: actor_achievements_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.actor_achievements_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: actor_achievements_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.actor_achievements_id_seq OWNED BY public.actor_achievements.id;


--
-- Name: actor_beliefs; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.actor_beliefs (
    id bigint NOT NULL,
    actor_id bigint NOT NULL,
    belief_id bigint NOT NULL,
    alignment double precision DEFAULT '0'::double precision NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: actor_beliefs_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.actor_beliefs_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: actor_beliefs_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.actor_beliefs_id_seq OWNED BY public.actor_beliefs.id;


--
-- Name: actor_causal_trajectory_beliefs; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.actor_causal_trajectory_beliefs (
    id bigint NOT NULL,
    actor_id bigint NOT NULL,
    causal_trajectory_id bigint NOT NULL,
    belief_strength double precision DEFAULT '0.5'::double precision NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: actor_causal_trajectory_beliefs_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.actor_causal_trajectory_beliefs_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: actor_causal_trajectory_beliefs_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.actor_causal_trajectory_beliefs_id_seq OWNED BY public.actor_causal_trajectory_beliefs.id;


--
-- Name: actor_events; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.actor_events (
    id bigint NOT NULL,
    actor_id bigint NOT NULL,
    tick bigint NOT NULL,
    event_type character varying(64) NOT NULL,
    context json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: actor_events_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.actor_events_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: actor_events_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.actor_events_id_seq OWNED BY public.actor_events.id;


--
-- Name: actor_faction; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.actor_faction (
    actor_id bigint NOT NULL,
    faction_id bigint NOT NULL,
    loyalty double precision DEFAULT '0.5'::double precision NOT NULL
);


--
-- Name: actor_mastery; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.actor_mastery (
    id bigint NOT NULL,
    actor_id bigint NOT NULL,
    vocation_id character varying(255) NOT NULL,
    level integer DEFAULT 1 NOT NULL,
    experience double precision DEFAULT '0'::double precision NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: actor_mastery_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.actor_mastery_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: actor_mastery_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.actor_mastery_id_seq OWNED BY public.actor_mastery.id;


--
-- Name: actor_religion; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.actor_religion (
    id bigint NOT NULL,
    actor_id bigint NOT NULL,
    religion_id bigint NOT NULL,
    believed_at_tick bigint DEFAULT '0'::bigint NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: actor_religion_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.actor_religion_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: actor_religion_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.actor_religion_id_seq OWNED BY public.actor_religion.id;


--
-- Name: actor_technologies; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.actor_technologies (
    id bigint NOT NULL,
    actor_id bigint NOT NULL,
    technology_id bigint NOT NULL,
    level double precision DEFAULT '0'::double precision NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: actor_technologies_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.actor_technologies_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: actor_technologies_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.actor_technologies_id_seq OWNED BY public.actor_technologies.id;


--
-- Name: actors; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.actors (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    name character varying(255) NOT NULL,
    archetype character varying(255) NOT NULL,
    traits json NOT NULL,
    biography text,
    is_alive boolean DEFAULT true NOT NULL,
    generation integer DEFAULT 1 NOT NULL,
    metrics json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    lineage_id character varying(64),
    parent_actor_id bigint,
    birth_tick bigint,
    death_tick bigint,
    life_stage character varying(32),
    trait_scan_status character varying(24) DEFAULT 'unknown'::character varying NOT NULL,
    vitality json,
    capabilities json,
    hero_stage character varying(32),
    is_heroic boolean DEFAULT false NOT NULL,
    heroic_type character varying(255),
    vocation_id character varying(255),
    stats json
);


--
-- Name: COLUMN actors.lineage_id; Type: COMMENT; Schema: public; Owner: -
--

COMMENT ON COLUMN public.actors.lineage_id IS 'Lineage/family id for genealogy and culture evolution trace';


--
-- Name: COLUMN actors.life_stage; Type: COMMENT; Schema: public; Owner: -
--

COMMENT ON COLUMN public.actors.life_stage IS 'birth | childhood | adult | elder | death';


--
-- Name: COLUMN actors.trait_scan_status; Type: COMMENT; Schema: public; Owner: -
--

COMMENT ON COLUMN public.actors.trait_scan_status IS 'unknown | estimated | confirmed';


--
-- Name: COLUMN actors.vitality; Type: COMMENT; Schema: public; Owner: -
--

COMMENT ON COLUMN public.actors.vitality IS 'Optional: health, age, fatigue, morale (0-1 or 0-100)';


--
-- Name: actors_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.actors_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: actors_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.actors_id_seq OWNED BY public.actors.id;


--
-- Name: agent_configs; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.agent_configs (
    id bigint NOT NULL,
    agent_name character varying(255) NOT NULL,
    personality character varying(255) DEFAULT 'Objective'::character varying NOT NULL,
    creativity integer DEFAULT 50 NOT NULL,
    themes json,
    model_type character varying(255) DEFAULT 'local'::character varying NOT NULL,
    local_endpoint character varying(255),
    model_name character varying(255),
    api_key character varying(255),
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    historian_profile_id bigint
);


--
-- Name: agent_configs_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.agent_configs_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: agent_configs_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.agent_configs_id_seq OWNED BY public.agent_configs.id;


--
-- Name: agent_decisions; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.agent_decisions (
    id bigint NOT NULL,
    actor_id bigint NOT NULL,
    universe_id bigint NOT NULL,
    tick integer NOT NULL,
    action_type character varying(255) NOT NULL,
    target_id bigint,
    utility_score double precision NOT NULL,
    traits_snapshot json NOT NULL,
    context_snapshot json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    impact json,
    reasoning text,
    confidence double precision
);


--
-- Name: agent_decisions_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.agent_decisions_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: agent_decisions_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.agent_decisions_id_seq OWNED BY public.agent_decisions.id;


--
-- Name: ai_key_pool; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.ai_key_pool (
    id bigint NOT NULL,
    provider character varying(255) NOT NULL,
    label character varying(255),
    key_encrypted text NOT NULL,
    model_group character varying(255),
    is_free boolean DEFAULT true NOT NULL,
    usage_count integer DEFAULT 0 NOT NULL,
    status character varying(255) DEFAULT 'active'::character varying NOT NULL,
    last_used_at timestamp(0) without time zone,
    cooldown_until timestamp(0) without time zone,
    metadata json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    tier character varying(255) DEFAULT 'free'::character varying NOT NULL,
    level integer DEFAULT 1 NOT NULL
);


--
-- Name: ai_key_pool_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.ai_key_pool_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: ai_key_pool_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.ai_key_pool_id_seq OWNED BY public.ai_key_pool.id;


--
-- Name: ai_logs; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.ai_logs (
    id bigint NOT NULL,
    feature character varying(255) NOT NULL,
    driver character varying(255) NOT NULL,
    input json,
    output json,
    latency_ms integer,
    status character varying(255) DEFAULT 'success'::character varying NOT NULL,
    error_message text,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    model character varying(255)
);


--
-- Name: ai_logs_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.ai_logs_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: ai_logs_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.ai_logs_id_seq OWNED BY public.ai_logs.id;


--
-- Name: ai_memories; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.ai_memories (
    id bigint NOT NULL,
    universe_id bigint,
    scope character varying(255) DEFAULT 'global'::character varying NOT NULL,
    category character varying(255) DEFAULT 'fact'::character varying NOT NULL,
    keywords text,
    content text NOT NULL,
    embedding json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    embedding_model character varying(255),
    embedding_version character varying(255),
    source character varying(255),
    importance integer DEFAULT 0 NOT NULL,
    expires_at timestamp(0) without time zone,
    content_hash character varying(40),
    tick bigint
);


--
-- Name: ai_memories_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.ai_memories_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: ai_memories_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.ai_memories_id_seq OWNED BY public.ai_memories.id;


--
-- Name: ai_provider_models; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.ai_provider_models (
    id bigint NOT NULL,
    provider character varying(255) NOT NULL,
    model_name character varying(255) NOT NULL,
    display_name character varying(255) NOT NULL,
    is_active boolean DEFAULT true NOT NULL,
    metadata json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: ai_provider_models_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.ai_provider_models_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: ai_provider_models_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.ai_provider_models_id_seq OWNED BY public.ai_provider_models.id;


--
-- Name: ai_settings; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.ai_settings (
    id bigint NOT NULL,
    key character varying(255) NOT NULL,
    value text,
    "group" character varying(255) DEFAULT 'general'::character varying NOT NULL,
    description character varying(255),
    is_secret boolean DEFAULT false NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: ai_settings_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.ai_settings_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: ai_settings_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.ai_settings_id_seq OWNED BY public.ai_settings.id;


--
-- Name: arena_batches; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.arena_batches (
    id uuid NOT NULL,
    generation integer DEFAULT 1 NOT NULL,
    universe_count integer DEFAULT 10 NOT NULL,
    ticks_per_universe integer DEFAULT 2000 NOT NULL,
    status character varying(255) DEFAULT 'pending'::character varying NOT NULL,
    started_at timestamp(0) without time zone,
    completed_at timestamp(0) without time zone,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    CONSTRAINT arena_batches_status_check CHECK (((status)::text = ANY ((ARRAY['pending'::character varying, 'running'::character varying, 'evaluating'::character varying, 'completed'::character varying])::text[])))
);


--
-- Name: artifacts; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.artifacts (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    creator_actor_id bigint,
    institution_id bigint,
    artifact_type character varying(64) NOT NULL,
    title character varying(255),
    theme character varying(255),
    culture character varying(255),
    tick_created bigint NOT NULL,
    impact_score double precision DEFAULT '0.5'::double precision NOT NULL,
    metadata json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: artifacts_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.artifacts_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: artifacts_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.artifacts_id_seq OWNED BY public.artifacts.id;


--
-- Name: attractor_instances; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.attractor_instances (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    attractor_type character varying(255) NOT NULL,
    strength double precision DEFAULT '1'::double precision NOT NULL,
    state_json json,
    spawned_by bigint,
    created_tick bigint NOT NULL,
    expires_tick bigint,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: COLUMN attractor_instances.attractor_type; Type: COMMENT; Schema: public; Owner: -
--

COMMENT ON COLUMN public.attractor_instances.attractor_type IS 'Matches civilization_attractors.name';


--
-- Name: COLUMN attractor_instances.spawned_by; Type: COMMENT; Schema: public; Owner: -
--

COMMENT ON COLUMN public.attractor_instances.spawned_by IS 'Parent attractor_instance id';


--
-- Name: attractor_instances_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.attractor_instances_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: attractor_instances_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.attractor_instances_id_seq OWNED BY public.attractor_instances.id;


--
-- Name: attractor_spawn_rules; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.attractor_spawn_rules (
    id bigint NOT NULL,
    parent_type character varying(255) NOT NULL,
    child_type character varying(255) NOT NULL,
    probability double precision DEFAULT '0'::double precision NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: attractor_spawn_rules_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.attractor_spawn_rules_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: attractor_spawn_rules_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.attractor_spawn_rules_id_seq OWNED BY public.attractor_spawn_rules.id;


--
-- Name: beliefs; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.beliefs (
    id bigint NOT NULL,
    name character varying(255) NOT NULL,
    type character varying(255) NOT NULL,
    trait_weights json NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: beliefs_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.beliefs_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: beliefs_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.beliefs_id_seq OWNED BY public.beliefs.id;


--
-- Name: branch_events; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.branch_events (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    from_tick bigint NOT NULL,
    event_type character varying(255) NOT NULL,
    payload json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: branch_events_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.branch_events_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: branch_events_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.branch_events_id_seq OWNED BY public.branch_events.id;


--
-- Name: cache; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.cache (
    key character varying(255) NOT NULL,
    value text NOT NULL,
    expiration integer NOT NULL
);


--
-- Name: cache_locks; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.cache_locks (
    key character varying(255) NOT NULL,
    owner character varying(255) NOT NULL,
    expiration integer NOT NULL
);


--
-- Name: calibration_benchmarks; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.calibration_benchmarks (
    id bigint NOT NULL,
    key character varying(255) NOT NULL,
    value numeric(18,6) NOT NULL,
    unit character varying(255),
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: calibration_benchmarks_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.calibration_benchmarks_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: calibration_benchmarks_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.calibration_benchmarks_id_seq OWNED BY public.calibration_benchmarks.id;


--
-- Name: causal_trajectories; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.causal_trajectories (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    created_tick bigint NOT NULL,
    prediction_tick bigint NOT NULL,
    text text NOT NULL,
    confidence double precision DEFAULT '0.5'::double precision NOT NULL,
    fulfilled boolean DEFAULT false NOT NULL,
    source_snapshot_metrics json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: causal_trajectories_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.causal_trajectories_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: causal_trajectories_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.causal_trajectories_id_seq OWNED BY public.causal_trajectories.id;


--
-- Name: chronicles; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.chronicles (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    from_tick bigint NOT NULL,
    to_tick bigint,
    type character varying(255) DEFAULT 'chronicle'::character varying NOT NULL,
    content text,
    perceived_archive_snapshot json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    embedding public.vector(384),
    raw_payload json,
    actor_id bigint,
    importance double precision,
    world_event_id uuid,
    parent_id bigint,
    animation_script json
);


--
-- Name: chronicles_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.chronicles_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: chronicles_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.chronicles_id_seq OWNED BY public.chronicles.id;


--
-- Name: civilization_attractors; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.civilization_attractors (
    id bigint NOT NULL,
    name character varying(255) NOT NULL,
    description text,
    activation_rules json,
    force_map json,
    decay_rate double precision DEFAULT '0.02'::double precision NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: COLUMN civilization_attractors.activation_rules; Type: COMMENT; Schema: public; Owner: -
--

COMMENT ON COLUMN public.civilization_attractors.activation_rules IS 'Same format as threshold_rules: key, op, value';


--
-- Name: COLUMN civilization_attractors.force_map; Type: COMMENT; Schema: public; Owner: -
--

COMMENT ON COLUMN public.civilization_attractors.force_map IS 'event_type => weight for probability modulation';


--
-- Name: civilization_attractors_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.civilization_attractors_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: civilization_attractors_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.civilization_attractors_id_seq OWNED BY public.civilization_attractors.id;


--
-- Name: civilization_policies; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.civilization_policies (
    id uuid NOT NULL,
    generation integer DEFAULT 1 NOT NULL,
    arena_batch_id uuid,
    parent_policy_id uuid,
    survival_priority double precision DEFAULT '1'::double precision NOT NULL,
    stability_priority double precision DEFAULT '0.6'::double precision NOT NULL,
    diversity_priority double precision DEFAULT '0.4'::double precision NOT NULL,
    fitness_score double precision,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: civilizations; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.civilizations (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    name character varying(255) NOT NULL,
    origin_tick bigint NOT NULL,
    collapse_tick bigint,
    culture_group character varying(255),
    dominant_religion_id bigint,
    capital_zone_id bigint,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: civilizations_history; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.civilizations_history (
    id bigint NOT NULL,
    civilization_id bigint NOT NULL,
    origin_story text,
    golden_age_story text,
    collapse_story text,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: civilizations_history_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.civilizations_history_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: civilizations_history_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.civilizations_history_id_seq OWNED BY public.civilizations_history.id;


--
-- Name: civilizations_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.civilizations_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: civilizations_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.civilizations_id_seq OWNED BY public.civilizations.id;


--
-- Name: cultural_artifacts; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.cultural_artifacts (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    civ_id bigint NOT NULL,
    author_id bigint,
    name character varying(255) NOT NULL,
    type character varying(255) NOT NULL,
    power_level double precision DEFAULT '1'::double precision NOT NULL,
    properties json,
    created_at_tick bigint NOT NULL,
    is_active boolean DEFAULT true NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: cultural_artifacts_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.cultural_artifacts_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: cultural_artifacts_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.cultural_artifacts_id_seq OWNED BY public.cultural_artifacts.id;


--
-- Name: demiurges; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.demiurges (
    id bigint NOT NULL,
    name character varying(255) NOT NULL,
    intention_type character varying(255) NOT NULL,
    will_power integer DEFAULT 100 NOT NULL,
    is_active boolean DEFAULT true NOT NULL,
    config json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    essence_pool double precision DEFAULT '0'::double precision NOT NULL
);


--
-- Name: demiurges_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.demiurges_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: demiurges_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.demiurges_id_seq OWNED BY public.demiurges.id;


--
-- Name: diplomatic_treaties; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.diplomatic_treaties (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    source_civ_id bigint NOT NULL,
    target_civ_id bigint NOT NULL,
    treaty_type character varying(255) NOT NULL,
    terms json,
    started_at_tick bigint NOT NULL,
    ends_at_tick bigint,
    is_active boolean DEFAULT true NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: diplomatic_treaties_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.diplomatic_treaties_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: diplomatic_treaties_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.diplomatic_treaties_id_seq OWNED BY public.diplomatic_treaties.id;


--
-- Name: discovered_axioms; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.discovered_axioms (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    tick_discovered integer NOT NULL,
    axiom_key character varying(255) NOT NULL,
    description text NOT NULL,
    hypothesized_effect text NOT NULL,
    confidence double precision DEFAULT '0.5'::double precision NOT NULL,
    status character varying(255) DEFAULT 'proposed'::character varying NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: discovered_axioms_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.discovered_axioms_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: discovered_axioms_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.discovered_axioms_id_seq OWNED BY public.discovered_axioms.id;


--
-- Name: epochs; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.epochs (
    id bigint NOT NULL,
    world_id bigint NOT NULL,
    name character varying(255) NOT NULL,
    theme character varying(255),
    description text,
    start_tick bigint DEFAULT '0'::bigint NOT NULL,
    end_tick bigint,
    axiom_modifiers json,
    status character varying(255) DEFAULT 'active'::character varying NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: epochs_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.epochs_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: epochs_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.epochs_id_seq OWNED BY public.epochs.id;


--
-- Name: eras; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.eras (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    start_tick bigint NOT NULL,
    end_tick bigint NOT NULL,
    title character varying(255) NOT NULL,
    summary text,
    detected_at_tick bigint,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: eras_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.eras_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: eras_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.eras_id_seq OWNED BY public.eras.id;


--
-- Name: event_triggers; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.event_triggers (
    id bigint NOT NULL,
    event_type character varying(255) NOT NULL,
    context_keys json,
    name_template character varying(255) NOT NULL,
    prompt_fragment text,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    threshold_rules json,
    scope character varying(255) DEFAULT 'universe'::character varying NOT NULL,
    probability double precision DEFAULT '0.2'::double precision NOT NULL,
    cooldown_ticks integer DEFAULT 10 NOT NULL
);


--
-- Name: COLUMN event_triggers.threshold_rules; Type: COMMENT; Schema: public; Owner: -
--

COMMENT ON COLUMN public.event_triggers.threshold_rules IS 'Rules to auto-detect event from state_vector metrics (key, op, value)';


--
-- Name: COLUMN event_triggers.scope; Type: COMMENT; Schema: public; Owner: -
--

COMMENT ON COLUMN public.event_triggers.scope IS 'universe, zone, or institution';


--
-- Name: COLUMN event_triggers.probability; Type: COMMENT; Schema: public; Owner: -
--

COMMENT ON COLUMN public.event_triggers.probability IS 'Fire probability when rules match';


--
-- Name: COLUMN event_triggers.cooldown_ticks; Type: COMMENT; Schema: public; Owner: -
--

COMMENT ON COLUMN public.event_triggers.cooldown_ticks IS 'Min ticks between fires of same event_type per universe';


--
-- Name: event_triggers_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.event_triggers_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: event_triggers_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.event_triggers_id_seq OWNED BY public.event_triggers.id;


--
-- Name: extradimensional_relics; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.extradimensional_relics (
    id bigint NOT NULL,
    world_id bigint NOT NULL,
    origin_universe_id integer,
    name character varying(255) NOT NULL,
    rarity character varying(255) DEFAULT 'common'::character varying NOT NULL,
    power_vector json,
    description text,
    metadata json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: extradimensional_relics_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.extradimensional_relics_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: extradimensional_relics_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.extradimensional_relics_id_seq OWNED BY public.extradimensional_relics.id;


--
-- Name: faction_relations; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.faction_relations (
    id bigint NOT NULL,
    from_faction_id bigint NOT NULL,
    to_faction_id bigint NOT NULL,
    type character varying(255) DEFAULT 'neutral'::character varying NOT NULL,
    tension double precision DEFAULT '0.5'::double precision NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: faction_relations_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.faction_relations_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: faction_relations_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.faction_relations_id_seq OWNED BY public.faction_relations.id;


--
-- Name: faction_technologies; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.faction_technologies (
    id bigint NOT NULL,
    faction_id bigint NOT NULL,
    technology_id bigint NOT NULL,
    unlock_status double precision DEFAULT '0'::double precision NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: faction_technologies_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.faction_technologies_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: faction_technologies_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.faction_technologies_id_seq OWNED BY public.faction_technologies.id;


--
-- Name: factions; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.factions (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    name character varying(255) NOT NULL,
    culture_bias character varying(255) DEFAULT 'conservative'::character varying NOT NULL,
    leader_id bigint,
    color character varying(255),
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: factions_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.factions_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: factions_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.factions_id_seq OWNED BY public.factions.id;


--
-- Name: failed_jobs; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.failed_jobs (
    id bigint NOT NULL,
    uuid character varying(255) NOT NULL,
    connection text NOT NULL,
    queue text NOT NULL,
    payload text NOT NULL,
    exception text NOT NULL,
    failed_at timestamp(0) without time zone DEFAULT CURRENT_TIMESTAMP NOT NULL
);


--
-- Name: failed_jobs_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.failed_jobs_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: failed_jobs_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.failed_jobs_id_seq OWNED BY public.failed_jobs.id;


--
-- Name: fitness_snapshots; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.fitness_snapshots (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    arena_batch_id uuid,
    tick integer NOT NULL,
    survival_score double precision DEFAULT '0'::double precision NOT NULL,
    stability_score double precision DEFAULT '0'::double precision NOT NULL,
    diversity_score double precision DEFAULT '0'::double precision NOT NULL,
    complexity_penalty double precision DEFAULT '0'::double precision NOT NULL,
    fitness_total double precision DEFAULT '0'::double precision NOT NULL,
    measured_at timestamp(0) without time zone DEFAULT CURRENT_TIMESTAMP NOT NULL
);


--
-- Name: fitness_snapshots_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.fitness_snapshots_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: fitness_snapshots_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.fitness_snapshots_id_seq OWNED BY public.fitness_snapshots.id;


--
-- Name: flavor_texts; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.flavor_texts (
    id bigint NOT NULL,
    vector_key character varying(255) NOT NULL,
    min_value numeric(10,6) DEFAULT '0'::numeric NOT NULL,
    max_value numeric(10,6) DEFAULT '1'::numeric NOT NULL,
    text text NOT NULL,
    locale character varying(255) DEFAULT 'en'::character varying NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: flavor_texts_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.flavor_texts_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: flavor_texts_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.flavor_texts_id_seq OWNED BY public.flavor_texts.id;


--
-- Name: historian_profiles; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.historian_profiles (
    id bigint NOT NULL,
    name character varying(255) NOT NULL,
    personality character varying(255),
    bias character varying(255),
    writing_style text,
    config json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: historian_profiles_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.historian_profiles_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: historian_profiles_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.historian_profiles_id_seq OWNED BY public.historian_profiles.id;


--
-- Name: historical_facts; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.historical_facts (
    id bigint NOT NULL,
    world_event_id uuid,
    universe_id bigint NOT NULL,
    tick bigint NOT NULL,
    year integer,
    zone_id bigint,
    civilization_id bigint,
    category character varying(64) NOT NULL,
    actors json,
    institutions json,
    metrics_before json,
    metrics_after json,
    facts json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    parent_id bigint
);


--
-- Name: historical_facts_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.historical_facts_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: historical_facts_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.historical_facts_id_seq OWNED BY public.historical_facts.id;


--
-- Name: ideas; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.ideas (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    origin_actor_id bigint,
    artifact_id bigint,
    theme character varying(255),
    influence_score double precision DEFAULT '0.1'::double precision NOT NULL,
    followers double precision DEFAULT '0'::double precision NOT NULL,
    birth_tick bigint NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    info_type character varying(32)
);


--
-- Name: ideas_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.ideas_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: ideas_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.ideas_id_seq OWNED BY public.ideas.id;


--
-- Name: institution_leaders; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.institution_leaders (
    id bigint NOT NULL,
    institution_id bigint NOT NULL,
    actor_id bigint NOT NULL,
    start_tick bigint NOT NULL,
    end_tick bigint,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: institution_leaders_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.institution_leaders_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: institution_leaders_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.institution_leaders_id_seq OWNED BY public.institution_leaders.id;


--
-- Name: institutional_entities; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.institutional_entities (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    name character varying(255) NOT NULL,
    entity_type character varying(255) NOT NULL,
    ideology_vector json,
    org_capacity double precision DEFAULT '1'::double precision NOT NULL,
    institutional_memory double precision DEFAULT '1'::double precision NOT NULL,
    legitimacy double precision DEFAULT '1'::double precision NOT NULL,
    influence_map json,
    spawned_at_tick integer NOT NULL,
    collapsed_at_tick integer,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    founder_actor_id bigint,
    idea_id bigint,
    institution_type character varying(64),
    status character varying(32),
    members integer,
    zone_id bigint,
    civilization_id bigint
);


--
-- Name: institutional_entities_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.institutional_entities_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: institutional_entities_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.institutional_entities_id_seq OWNED BY public.institutional_entities.id;


--
-- Name: job_batches; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.job_batches (
    id character varying(255) NOT NULL,
    name character varying(255) NOT NULL,
    total_jobs integer NOT NULL,
    pending_jobs integer NOT NULL,
    failed_jobs integer NOT NULL,
    failed_job_ids text NOT NULL,
    options text,
    cancelled_at integer,
    created_at integer NOT NULL,
    finished_at integer
);


--
-- Name: jobs; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.jobs (
    id bigint NOT NULL,
    queue character varying(255) NOT NULL,
    payload text NOT NULL,
    attempts smallint NOT NULL,
    reserved_at integer,
    available_at integer NOT NULL,
    created_at integer NOT NULL
);


--
-- Name: jobs_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.jobs_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: jobs_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.jobs_id_seq OWNED BY public.jobs.id;


--
-- Name: legacy_vaults; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.legacy_vaults (
    id bigint NOT NULL,
    world_id bigint NOT NULL,
    entity_name character varying(255) NOT NULL,
    entity_type character varying(255) NOT NULL,
    legacy_data json NOT NULL,
    archived_at_tick integer NOT NULL,
    impact_score double precision DEFAULT '0'::double precision NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: legacy_vaults_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.legacy_vaults_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: legacy_vaults_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.legacy_vaults_id_seq OWNED BY public.legacy_vaults.id;


--
-- Name: legendary_agents; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.legendary_agents (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    original_agent_id bigint NOT NULL,
    name character varying(255) NOT NULL,
    archetype character varying(255) NOT NULL,
    fate_tags json NOT NULL,
    biography text,
    image_url character varying(255),
    tick_discovered bigint NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    alignment_id bigint,
    is_transcendental boolean DEFAULT false NOT NULL,
    soul_metadata json,
    heresy_score double precision DEFAULT '0'::double precision NOT NULL,
    is_isekai boolean DEFAULT false NOT NULL
);


--
-- Name: legendary_agents_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.legendary_agents_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: legendary_agents_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.legendary_agents_id_seq OWNED BY public.legendary_agents.id;


--
-- Name: legends; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.legends (
    id bigint NOT NULL,
    actor_id bigint,
    legendary_agent_id bigint,
    title character varying(255),
    story text,
    power_score double precision DEFAULT '0'::double precision NOT NULL,
    legend_level smallint DEFAULT '1'::smallint NOT NULL,
    achievement_ids json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: legends_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.legends_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: legends_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.legends_id_seq OWNED BY public.legends.id;


--
-- Name: material_instances; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.material_instances (
    id bigint NOT NULL,
    material_id bigint NOT NULL,
    universe_id bigint NOT NULL,
    lifecycle character varying(255) DEFAULT 'dormant'::character varying NOT NULL,
    activated_at_tick bigint,
    context json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: material_instances_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.material_instances_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: material_instances_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.material_instances_id_seq OWNED BY public.material_instances.id;


--
-- Name: material_logs; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.material_logs (
    id bigint NOT NULL,
    material_instance_id bigint NOT NULL,
    event character varying(255) NOT NULL,
    tick bigint,
    payload json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: material_logs_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.material_logs_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: material_logs_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.material_logs_id_seq OWNED BY public.material_logs.id;


--
-- Name: material_mutations; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.material_mutations (
    id bigint NOT NULL,
    parent_material_id bigint NOT NULL,
    child_material_id bigint NOT NULL,
    trigger_condition character varying(255),
    context_constraint json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: material_mutations_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.material_mutations_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: material_mutations_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.material_mutations_id_seq OWNED BY public.material_mutations.id;


--
-- Name: material_pressures; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.material_pressures (
    id bigint NOT NULL,
    material_id bigint NOT NULL,
    vector_key character varying(255) NOT NULL,
    coefficient numeric(10,6) DEFAULT '0'::numeric NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: material_pressures_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.material_pressures_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: material_pressures_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.material_pressures_id_seq OWNED BY public.material_pressures.id;


--
-- Name: material_reactions; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.material_reactions (
    id bigint NOT NULL,
    slug character varying(255) NOT NULL,
    name character varying(255),
    inputs json NOT NULL,
    outputs json NOT NULL,
    condition text,
    rate double precision DEFAULT '1'::double precision NOT NULL,
    energy_cost double precision DEFAULT '0'::double precision NOT NULL,
    entropy_produced double precision DEFAULT '0'::double precision NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: material_reactions_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.material_reactions_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: material_reactions_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.material_reactions_id_seq OWNED BY public.material_reactions.id;


--
-- Name: materials; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.materials (
    id bigint NOT NULL,
    name character varying(255) NOT NULL,
    slug character varying(255) NOT NULL,
    description text,
    ontology character varying(255) NOT NULL,
    lifecycle character varying(255) DEFAULT 'dormant'::character varying NOT NULL,
    inputs json,
    outputs json,
    pressure_coefficients json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: materials_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.materials_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: materials_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.materials_id_seq OWNED BY public.materials.id;


--
-- Name: migrations; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.migrations (
    id integer NOT NULL,
    migration character varying(255) NOT NULL,
    batch integer NOT NULL
);


--
-- Name: migrations_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.migrations_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: migrations_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.migrations_id_seq OWNED BY public.migrations.id;


--
-- Name: multiverses; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.multiverses (
    id bigint NOT NULL,
    name character varying(255) NOT NULL,
    slug character varying(255) NOT NULL,
    config json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: multiverses_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.multiverses_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: multiverses_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.multiverses_id_seq OWNED BY public.multiverses.id;


--
-- Name: myth_scars; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.myth_scars (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    zone_id character varying(255) NOT NULL,
    name character varying(255) NOT NULL,
    description text,
    severity double precision DEFAULT '0.5'::double precision NOT NULL,
    decay_rate double precision DEFAULT '0.01'::double precision NOT NULL,
    created_at_tick bigint NOT NULL,
    resolved_at_tick bigint,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: myth_scars_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.myth_scars_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: myth_scars_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.myth_scars_id_seq OWNED BY public.myth_scars.id;


--
-- Name: myths; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.myths (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    chronicle_id bigint,
    myth_type character varying(32) NOT NULL,
    story text NOT NULL,
    source_events json,
    impact double precision DEFAULT '0'::double precision NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: myths_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.myths_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: myths_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.myths_id_seq OWNED BY public.myths.id;


--
-- Name: narrative_edges; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.narrative_edges (
    id bigint NOT NULL,
    from_node_id bigint NOT NULL,
    to_node_id bigint NOT NULL,
    edge_type character varying(64) NOT NULL,
    perspective character varying(32),
    weight double precision,
    metadata json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: narrative_edges_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.narrative_edges_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: narrative_edges_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.narrative_edges_id_seq OWNED BY public.narrative_edges.id;


--
-- Name: narrative_feedback_signals; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.narrative_feedback_signals (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    apply_at_tick bigint NOT NULL,
    type character varying(32) DEFAULT 'omen'::character varying NOT NULL,
    payload json NOT NULL,
    status character varying(16) DEFAULT 'pending'::character varying NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: narrative_feedback_signals_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.narrative_feedback_signals_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: narrative_feedback_signals_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.narrative_feedback_signals_id_seq OWNED BY public.narrative_feedback_signals.id;


--
-- Name: narrative_jobs; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.narrative_jobs (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    engine character varying(64) NOT NULL,
    payload json NOT NULL,
    status character varying(32) DEFAULT 'pending'::character varying NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: narrative_jobs_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.narrative_jobs_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: narrative_jobs_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.narrative_jobs_id_seq OWNED BY public.narrative_jobs.id;


--
-- Name: narrative_nodes; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.narrative_nodes (
    id bigint NOT NULL,
    node_type character varying(32) NOT NULL,
    ref_type character varying(64),
    ref_id bigint,
    universe_id bigint NOT NULL,
    metadata json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: narrative_nodes_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.narrative_nodes_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: narrative_nodes_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.narrative_nodes_id_seq OWNED BY public.narrative_nodes.id;


--
-- Name: narrative_series; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.narrative_series (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    title character varying(255) NOT NULL,
    genre_key character varying(255) DEFAULT 'wuxia'::character varying NOT NULL,
    current_book_index integer DEFAULT 1 NOT NULL,
    total_chapters_generated integer DEFAULT 0 NOT NULL,
    status character varying(255) DEFAULT 'draft'::character varying NOT NULL,
    config json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    slug character varying(255),
    published_at timestamp(0) without time zone,
    description text
);


--
-- Name: narrative_series_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.narrative_series_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: narrative_series_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.narrative_series_id_seq OWNED BY public.narrative_series.id;


--
-- Name: narrative_states; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.narrative_states (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    current_arc character varying(255) DEFAULT 'Genesis'::character varying NOT NULL,
    active_conflicts json,
    dominant_ideologies json,
    last_tick integer DEFAULT 0 NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: narrative_states_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.narrative_states_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: narrative_states_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.narrative_states_id_seq OWNED BY public.narrative_states.id;


--
-- Name: narratives; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.narratives (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    tick_born bigint NOT NULL,
    story text NOT NULL,
    virality double precision DEFAULT '1'::double precision NOT NULL,
    distortion double precision DEFAULT '0'::double precision NOT NULL,
    field_effects json,
    tags json,
    is_active boolean DEFAULT true NOT NULL,
    source_event_id bigint,
    news_headline character varying(255),
    news_slogan character varying(255),
    vfx_config json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: narratives_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.narratives_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: narratives_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.narratives_id_seq OWNED BY public.narratives.id;


--
-- Name: password_reset_tokens; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.password_reset_tokens (
    email character varying(255) NOT NULL,
    token character varying(255) NOT NULL,
    created_at timestamp(0) without time zone
);


--
-- Name: personal_access_tokens; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.personal_access_tokens (
    id bigint NOT NULL,
    tokenable_type character varying(255) NOT NULL,
    tokenable_id bigint NOT NULL,
    name text NOT NULL,
    token character varying(64) NOT NULL,
    abilities text,
    last_used_at timestamp(0) without time zone,
    expires_at timestamp(0) without time zone,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: personal_access_tokens_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.personal_access_tokens_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: personal_access_tokens_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.personal_access_tokens_id_seq OWNED BY public.personal_access_tokens.id;


--
-- Name: religions; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.religions (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    name character varying(255) NOT NULL,
    origin_myth_id bigint,
    founder_actor_id bigint,
    doctrine text,
    spread_rate double precision DEFAULT '0.1'::double precision NOT NULL,
    followers integer DEFAULT 0 NOT NULL,
    holy_sites json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: religions_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.religions_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: religions_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.religions_id_seq OWNED BY public.religions.id;


--
-- Name: rule_proposals; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.rule_proposals (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    tick integer NOT NULL,
    dsl text NOT NULL,
    sandbox_result json,
    deployed_at timestamp(0) without time zone,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    version character varying(32),
    engine_manifest_snapshot json
);


--
-- Name: rule_proposals_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.rule_proposals_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: rule_proposals_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.rule_proposals_id_seq OWNED BY public.rule_proposals.id;


--
-- Name: ruleset_combine_rules; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.ruleset_combine_rules (
    id bigint NOT NULL,
    ruleset_a_id character varying(255) NOT NULL,
    ruleset_b_id character varying(255) NOT NULL,
    conflict_strategy character varying(255) DEFAULT 'stricter_wins'::character varying NOT NULL,
    dimension_overrides jsonb,
    hybrid_outcome_id character varying(255),
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: ruleset_combine_rules_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.ruleset_combine_rules_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: ruleset_combine_rules_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.ruleset_combine_rules_id_seq OWNED BY public.ruleset_combine_rules.id;


--
-- Name: ruleset_definitions; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.ruleset_definitions (
    id character varying(255) NOT NULL,
    name character varying(255) NOT NULL,
    extends character varying(255),
    tier smallint DEFAULT '0'::smallint NOT NULL,
    tier_label character varying(50),
    priority integer DEFAULT 50 NOT NULL,
    weight double precision DEFAULT '1'::double precision NOT NULL,
    tags jsonb,
    physics jsonb,
    energy_systems jsonb,
    metaphysics jsonb,
    power_law jsonb,
    social_constraints jsonb,
    emergence_rules jsonb,
    knowledge_system jsonb,
    individual_access jsonb,
    temporal_dynamics jsonb,
    tier_ceiling jsonb,
    tier_floor jsonb,
    ascension_conditions jsonb,
    descent_conditions jsonb,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: ruleset_tiers; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.ruleset_tiers (
    tier smallint NOT NULL,
    label character varying(50) NOT NULL,
    description text,
    ontology text,
    entity_ceiling character varying(100),
    examples jsonb,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: schools; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.schools (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    founder_actor_id bigint,
    idea_id bigint NOT NULL,
    name character varying(255) NOT NULL,
    members integer DEFAULT 0 NOT NULL,
    influence double precision DEFAULT '0.1'::double precision NOT NULL,
    status character varying(32),
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: schools_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.schools_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: schools_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.schools_id_seq OWNED BY public.schools.id;


--
-- Name: serial_chapters; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.serial_chapters (
    id bigint NOT NULL,
    series_id bigint NOT NULL,
    chronicle_id bigint,
    book_index integer DEFAULT 1 NOT NULL,
    chapter_index integer DEFAULT 1 NOT NULL,
    title character varying(255),
    content text NOT NULL,
    tick_start bigint DEFAULT '0'::bigint NOT NULL,
    tick_end bigint,
    needs_review boolean DEFAULT true NOT NULL,
    canonized_at timestamp(0) without time zone,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: serial_chapters_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.serial_chapters_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: serial_chapters_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.serial_chapters_id_seq OWNED BY public.serial_chapters.id;


--
-- Name: sessions; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.sessions (
    id character varying(255) NOT NULL,
    user_id bigint,
    ip_address character varying(45),
    user_agent text,
    payload text NOT NULL,
    last_activity integer NOT NULL
);


--
-- Name: simulation_tick_manifests; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.simulation_tick_manifests (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    tick integer NOT NULL,
    seed bigint NOT NULL,
    engines_ran json,
    engines_skipped json,
    effects json,
    events json,
    state_diff json,
    elapsed_ms double precision,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: simulation_tick_manifests_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.simulation_tick_manifests_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: simulation_tick_manifests_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.simulation_tick_manifests_id_seq OWNED BY public.simulation_tick_manifests.id;


--
-- Name: skills; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.skills (
    id bigint NOT NULL,
    vocation_id character varying(255) NOT NULL,
    name character varying(255) NOT NULL,
    element jsonb NOT NULL,
    cost integer DEFAULT 0 NOT NULL,
    rule_dsl text NOT NULL,
    metadata jsonb,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: skills_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.skills_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: skills_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.skills_id_seq OWNED BY public.skills.id;


--
-- Name: social_contracts; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.social_contracts (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    type character varying(255) NOT NULL,
    participants json NOT NULL,
    strictness double precision DEFAULT '0.5'::double precision NOT NULL,
    duration integer,
    created_at_tick integer DEFAULT 0 NOT NULL,
    expires_at_tick integer,
    institutional_entity_id bigint,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: social_contracts_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.social_contracts_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: social_contracts_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.social_contracts_id_seq OWNED BY public.social_contracts.id;


--
-- Name: story_bibles; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.story_bibles (
    id bigint NOT NULL,
    series_id bigint NOT NULL,
    characters json,
    locations json,
    lore json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: story_bibles_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.story_bibles_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: story_bibles_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.story_bibles_id_seq OWNED BY public.story_bibles.id;


--
-- Name: supreme_entities; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.supreme_entities (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    name character varying(255) NOT NULL,
    entity_type character varying(255) NOT NULL,
    domain character varying(255),
    description text,
    power_level double precision DEFAULT '0.1'::double precision NOT NULL,
    alignment json,
    status character varying(255) DEFAULT 'active'::character varying NOT NULL,
    ascended_at_tick integer,
    fallen_at_tick integer,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    karma double precision DEFAULT '0'::double precision NOT NULL,
    karma_metadata json,
    actor_id bigint,
    CONSTRAINT supreme_entities_entity_type_check CHECK (((entity_type)::text = ANY ((ARRAY['world_will'::character varying, 'deity'::character varying, 'primordial_beast'::character varying, 'outer_god'::character varying])::text[]))),
    CONSTRAINT supreme_entities_status_check CHECK (((status)::text = ANY ((ARRAY['dormant'::character varying, 'active'::character varying, 'sealed'::character varying, 'fallen'::character varying])::text[])))
);


--
-- Name: supreme_entities_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.supreme_entities_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: supreme_entities_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.supreme_entities_id_seq OWNED BY public.supreme_entities.id;


--
-- Name: technologies; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.technologies (
    id bigint NOT NULL,
    name character varying(255) NOT NULL,
    code character varying(255) NOT NULL,
    description text,
    requirements json,
    effects json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: technologies_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.technologies_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: technologies_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.technologies_id_seq OWNED BY public.technologies.id;


--
-- Name: universe_achievements; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.universe_achievements (
    id bigint NOT NULL,
    achievement_id bigint NOT NULL,
    universe_id bigint NOT NULL,
    unlocked_at timestamp(0) without time zone,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: universe_achievements_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.universe_achievements_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: universe_achievements_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.universe_achievements_id_seq OWNED BY public.universe_achievements.id;


--
-- Name: universe_bridges; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.universe_bridges (
    id bigint NOT NULL,
    source_universe_id bigint NOT NULL,
    target_universe_id bigint NOT NULL,
    bridge_type character varying(255) DEFAULT 'causal'::character varying NOT NULL,
    resonance_level double precision DEFAULT '0.1'::double precision NOT NULL,
    is_active boolean DEFAULT true NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    convergence_score double precision DEFAULT '0'::double precision NOT NULL,
    last_synced_tick bigint
);


--
-- Name: universe_bridges_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.universe_bridges_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: universe_bridges_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.universe_bridges_id_seq OWNED BY public.universe_bridges.id;


--
-- Name: universe_decision_models; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.universe_decision_models (
    id uuid NOT NULL,
    universe_id bigint NOT NULL,
    policy_id uuid,
    model_type character varying(255) DEFAULT 'linear'::character varying NOT NULL,
    weight_vector jsonb,
    interaction_matrix jsonb,
    threshold_vector jsonb,
    context_weights jsonb,
    generation integer DEFAULT 1 NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    CONSTRAINT universe_decision_models_model_type_check CHECK (((model_type)::text = ANY ((ARRAY['linear'::character varying, 'sigmoid'::character varying, 'polynomial'::character varying, 'context_aware'::character varying])::text[])))
);


--
-- Name: universe_histories; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.universe_histories (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    full_text text NOT NULL,
    from_tick bigint,
    to_tick bigint,
    generated_at timestamp(0) without time zone NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: universe_histories_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.universe_histories_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: universe_histories_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.universe_histories_id_seq OWNED BY public.universe_histories.id;


--
-- Name: universe_interactions; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.universe_interactions (
    id bigint NOT NULL,
    universe_a_id bigint NOT NULL,
    universe_b_id bigint NOT NULL,
    interaction_type character varying(255) NOT NULL,
    payload json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    resonance_level double precision DEFAULT '0'::double precision NOT NULL,
    synchronicity_score double precision DEFAULT '0'::double precision NOT NULL
);


--
-- Name: universe_interactions_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.universe_interactions_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: universe_interactions_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.universe_interactions_id_seq OWNED BY public.universe_interactions.id;


--
-- Name: universe_snapshots; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.universe_snapshots (
    id bigint NOT NULL,
    universe_id bigint NOT NULL,
    tick bigint NOT NULL,
    state_vector json NOT NULL,
    entropy numeric(10,6),
    stability_index numeric(10,6),
    metrics json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    schema_version smallint DEFAULT '1'::smallint NOT NULL
);


--
-- Name: universe_snapshots_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.universe_snapshots_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: universe_snapshots_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.universe_snapshots_id_seq OWNED BY public.universe_snapshots.id;


--
-- Name: universes; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.universes (
    id bigint NOT NULL,
    world_id bigint NOT NULL,
    multiverse_id bigint,
    parent_universe_id bigint,
    current_tick bigint DEFAULT '0'::bigint NOT NULL,
    status character varying(255) DEFAULT 'active'::character varying NOT NULL,
    state_vector json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    level integer DEFAULT 1 NOT NULL,
    epoch integer DEFAULT 1 NOT NULL,
    name character varying(255),
    observation_load double precision DEFAULT '0'::double precision NOT NULL,
    last_observed_at timestamp(0) without time zone,
    observer_bonus double precision DEFAULT '0'::double precision NOT NULL,
    seed bigint DEFAULT '0'::bigint NOT NULL,
    structural_coherence double precision DEFAULT '0'::double precision NOT NULL,
    entropy double precision DEFAULT '0'::double precision NOT NULL,
    policy_id uuid,
    arena_batch_id uuid,
    random_seed bigint DEFAULT '0'::bigint NOT NULL,
    arena_status character varying(255) DEFAULT 'pending'::character varying NOT NULL,
    kernel_genome json,
    fitness_score double precision DEFAULT '0'::double precision NOT NULL,
    engine_manifest json,
    forked_at_tick bigint,
    axioms jsonb,
    saga_id bigint,
    CONSTRAINT universes_arena_status_check CHECK (((arena_status)::text = ANY ((ARRAY['pending'::character varying, 'running'::character varying, 'completed'::character varying])::text[])))
);


--
-- Name: COLUMN universes.seed; Type: COMMENT; Schema: public; Owner: -
--

COMMENT ON COLUMN public.universes.seed IS 'Universe Seed for Deterministic Simulation';


--
-- Name: COLUMN universes.axioms; Type: COMMENT; Schema: public; Owner: -
--

COMMENT ON COLUMN public.universes.axioms IS 'Physical constants and fundamental laws of this universe';


--
-- Name: universes_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.universes_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: universes_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.universes_id_seq OWNED BY public.universes.id;


--
-- Name: user_claims; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.user_claims (
    id bigint NOT NULL,
    user_id bigint NOT NULL,
    achievement_id bigint NOT NULL,
    universe_id bigint,
    claimed_at timestamp(0) without time zone DEFAULT CURRENT_TIMESTAMP NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: user_claims_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.user_claims_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: user_claims_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.user_claims_id_seq OWNED BY public.user_claims.id;


--
-- Name: users; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.users (
    id bigint NOT NULL,
    name character varying(255) NOT NULL,
    email character varying(255) NOT NULL,
    email_verified_at timestamp(0) without time zone,
    password character varying(255) NOT NULL,
    remember_token character varying(100),
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: users_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.users_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: users_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.users_id_seq OWNED BY public.users.id;


--
-- Name: visual_branches; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.visual_branches (
    id bigint NOT NULL,
    legendary_agent_id bigint NOT NULL,
    parent_branch_id bigint,
    visual_dna json,
    fork_tick bigint NOT NULL,
    fork_reason character varying(255),
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: visual_branches_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.visual_branches_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: visual_branches_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.visual_branches_id_seq OWNED BY public.visual_branches.id;


--
-- Name: visual_mutations; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.visual_mutations (
    id bigint NOT NULL,
    visual_branch_id bigint NOT NULL,
    type character varying(255) NOT NULL,
    severity integer NOT NULL,
    modifiers json NOT NULL,
    trigger_event character varying(255),
    tick bigint NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: visual_mutations_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.visual_mutations_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: visual_mutations_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.visual_mutations_id_seq OWNED BY public.visual_mutations.id;


--
-- Name: vocation_definitions; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.vocation_definitions (
    id character varying(255) NOT NULL,
    name character varying(255) NOT NULL,
    tier integer DEFAULT 0 CONSTRAINT vocation_definitions_min_tier_not_null NOT NULL,
    tags jsonb,
    motivation_profile jsonb NOT NULL,
    requirements jsonb,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    element_affinity jsonb,
    evolves_to character varying(255)
);


--
-- Name: world_events; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.world_events (
    id uuid NOT NULL,
    universe_id bigint NOT NULL,
    tick integer NOT NULL,
    type character varying(64) NOT NULL,
    payload json,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    parent_id bigint
);


--
-- Name: world_ruleset_runtime; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.world_ruleset_runtime (
    id bigint NOT NULL,
    world_id bigint NOT NULL,
    ruleset_id character varying(255) NOT NULL,
    active_tick bigint DEFAULT '0'::bigint NOT NULL,
    ambient_energy jsonb,
    reality_stability double precision DEFAULT '1'::double precision NOT NULL,
    dynamic_axioms jsonb,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);


--
-- Name: world_ruleset_runtime_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.world_ruleset_runtime_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: world_ruleset_runtime_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.world_ruleset_runtime_id_seq OWNED BY public.world_ruleset_runtime.id;


--
-- Name: worlds; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.worlds (
    id bigint NOT NULL,
    multiverse_id bigint,
    name character varying(255) NOT NULL,
    slug character varying(255) NOT NULL,
    axiom json,
    world_seed json,
    origin character varying(255) DEFAULT 'generic'::character varying NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    current_genre character varying(255) DEFAULT 'wuxia'::character varying NOT NULL,
    base_genre character varying(255) DEFAULT 'wuxia'::character varying NOT NULL,
    active_genre_weights json,
    is_autonomic boolean DEFAULT false NOT NULL,
    global_tick bigint DEFAULT '0'::bigint NOT NULL,
    is_chaotic boolean DEFAULT false NOT NULL,
    snapshot_interval integer DEFAULT 1 NOT NULL,
    primary_ruleset_id character varying(255) DEFAULT 'realistic_modern'::character varying NOT NULL,
    civilization_era character varying(255),
    power_system_type character varying(255),
    power_system_bootstrap_energy double precision DEFAULT '0'::double precision NOT NULL,
    version integer DEFAULT 1 NOT NULL
);


--
-- Name: worlds_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.worlds_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: worlds_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.worlds_id_seq OWNED BY public.worlds.id;


--
-- Name: achievements id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.achievements ALTER COLUMN id SET DEFAULT nextval('public.achievements_id_seq'::regclass);


--
-- Name: actor_achievements id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_achievements ALTER COLUMN id SET DEFAULT nextval('public.actor_achievements_id_seq'::regclass);


--
-- Name: actor_beliefs id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_beliefs ALTER COLUMN id SET DEFAULT nextval('public.actor_beliefs_id_seq'::regclass);


--
-- Name: actor_causal_trajectory_beliefs id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_causal_trajectory_beliefs ALTER COLUMN id SET DEFAULT nextval('public.actor_causal_trajectory_beliefs_id_seq'::regclass);


--
-- Name: actor_events id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_events ALTER COLUMN id SET DEFAULT nextval('public.actor_events_id_seq'::regclass);


--
-- Name: actor_mastery id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_mastery ALTER COLUMN id SET DEFAULT nextval('public.actor_mastery_id_seq'::regclass);


--
-- Name: actor_religion id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_religion ALTER COLUMN id SET DEFAULT nextval('public.actor_religion_id_seq'::regclass);


--
-- Name: actor_technologies id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_technologies ALTER COLUMN id SET DEFAULT nextval('public.actor_technologies_id_seq'::regclass);


--
-- Name: actors id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actors ALTER COLUMN id SET DEFAULT nextval('public.actors_id_seq'::regclass);


--
-- Name: agent_configs id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.agent_configs ALTER COLUMN id SET DEFAULT nextval('public.agent_configs_id_seq'::regclass);


--
-- Name: agent_decisions id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.agent_decisions ALTER COLUMN id SET DEFAULT nextval('public.agent_decisions_id_seq'::regclass);


--
-- Name: ai_key_pool id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ai_key_pool ALTER COLUMN id SET DEFAULT nextval('public.ai_key_pool_id_seq'::regclass);


--
-- Name: ai_logs id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ai_logs ALTER COLUMN id SET DEFAULT nextval('public.ai_logs_id_seq'::regclass);


--
-- Name: ai_memories id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ai_memories ALTER COLUMN id SET DEFAULT nextval('public.ai_memories_id_seq'::regclass);


--
-- Name: ai_provider_models id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ai_provider_models ALTER COLUMN id SET DEFAULT nextval('public.ai_provider_models_id_seq'::regclass);


--
-- Name: ai_settings id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ai_settings ALTER COLUMN id SET DEFAULT nextval('public.ai_settings_id_seq'::regclass);


--
-- Name: artifacts id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.artifacts ALTER COLUMN id SET DEFAULT nextval('public.artifacts_id_seq'::regclass);


--
-- Name: attractor_instances id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.attractor_instances ALTER COLUMN id SET DEFAULT nextval('public.attractor_instances_id_seq'::regclass);


--
-- Name: attractor_spawn_rules id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.attractor_spawn_rules ALTER COLUMN id SET DEFAULT nextval('public.attractor_spawn_rules_id_seq'::regclass);


--
-- Name: beliefs id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.beliefs ALTER COLUMN id SET DEFAULT nextval('public.beliefs_id_seq'::regclass);


--
-- Name: branch_events id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.branch_events ALTER COLUMN id SET DEFAULT nextval('public.branch_events_id_seq'::regclass);


--
-- Name: calibration_benchmarks id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.calibration_benchmarks ALTER COLUMN id SET DEFAULT nextval('public.calibration_benchmarks_id_seq'::regclass);


--
-- Name: causal_trajectories id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.causal_trajectories ALTER COLUMN id SET DEFAULT nextval('public.causal_trajectories_id_seq'::regclass);


--
-- Name: chronicles id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.chronicles ALTER COLUMN id SET DEFAULT nextval('public.chronicles_id_seq'::regclass);


--
-- Name: civilization_attractors id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.civilization_attractors ALTER COLUMN id SET DEFAULT nextval('public.civilization_attractors_id_seq'::regclass);


--
-- Name: civilizations id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.civilizations ALTER COLUMN id SET DEFAULT nextval('public.civilizations_id_seq'::regclass);


--
-- Name: civilizations_history id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.civilizations_history ALTER COLUMN id SET DEFAULT nextval('public.civilizations_history_id_seq'::regclass);


--
-- Name: cultural_artifacts id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.cultural_artifacts ALTER COLUMN id SET DEFAULT nextval('public.cultural_artifacts_id_seq'::regclass);


--
-- Name: demiurges id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.demiurges ALTER COLUMN id SET DEFAULT nextval('public.demiurges_id_seq'::regclass);


--
-- Name: diplomatic_treaties id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.diplomatic_treaties ALTER COLUMN id SET DEFAULT nextval('public.diplomatic_treaties_id_seq'::regclass);


--
-- Name: discovered_axioms id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.discovered_axioms ALTER COLUMN id SET DEFAULT nextval('public.discovered_axioms_id_seq'::regclass);


--
-- Name: epochs id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.epochs ALTER COLUMN id SET DEFAULT nextval('public.epochs_id_seq'::regclass);


--
-- Name: eras id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.eras ALTER COLUMN id SET DEFAULT nextval('public.eras_id_seq'::regclass);


--
-- Name: event_triggers id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.event_triggers ALTER COLUMN id SET DEFAULT nextval('public.event_triggers_id_seq'::regclass);


--
-- Name: extradimensional_relics id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.extradimensional_relics ALTER COLUMN id SET DEFAULT nextval('public.extradimensional_relics_id_seq'::regclass);


--
-- Name: faction_relations id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.faction_relations ALTER COLUMN id SET DEFAULT nextval('public.faction_relations_id_seq'::regclass);


--
-- Name: faction_technologies id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.faction_technologies ALTER COLUMN id SET DEFAULT nextval('public.faction_technologies_id_seq'::regclass);


--
-- Name: factions id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.factions ALTER COLUMN id SET DEFAULT nextval('public.factions_id_seq'::regclass);


--
-- Name: failed_jobs id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.failed_jobs ALTER COLUMN id SET DEFAULT nextval('public.failed_jobs_id_seq'::regclass);


--
-- Name: fitness_snapshots id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.fitness_snapshots ALTER COLUMN id SET DEFAULT nextval('public.fitness_snapshots_id_seq'::regclass);


--
-- Name: flavor_texts id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.flavor_texts ALTER COLUMN id SET DEFAULT nextval('public.flavor_texts_id_seq'::regclass);


--
-- Name: historian_profiles id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.historian_profiles ALTER COLUMN id SET DEFAULT nextval('public.historian_profiles_id_seq'::regclass);


--
-- Name: historical_facts id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.historical_facts ALTER COLUMN id SET DEFAULT nextval('public.historical_facts_id_seq'::regclass);


--
-- Name: ideas id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ideas ALTER COLUMN id SET DEFAULT nextval('public.ideas_id_seq'::regclass);


--
-- Name: institution_leaders id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.institution_leaders ALTER COLUMN id SET DEFAULT nextval('public.institution_leaders_id_seq'::regclass);


--
-- Name: institutional_entities id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.institutional_entities ALTER COLUMN id SET DEFAULT nextval('public.institutional_entities_id_seq'::regclass);


--
-- Name: jobs id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.jobs ALTER COLUMN id SET DEFAULT nextval('public.jobs_id_seq'::regclass);


--
-- Name: legacy_vaults id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.legacy_vaults ALTER COLUMN id SET DEFAULT nextval('public.legacy_vaults_id_seq'::regclass);


--
-- Name: legendary_agents id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.legendary_agents ALTER COLUMN id SET DEFAULT nextval('public.legendary_agents_id_seq'::regclass);


--
-- Name: legends id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.legends ALTER COLUMN id SET DEFAULT nextval('public.legends_id_seq'::regclass);


--
-- Name: material_instances id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.material_instances ALTER COLUMN id SET DEFAULT nextval('public.material_instances_id_seq'::regclass);


--
-- Name: material_logs id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.material_logs ALTER COLUMN id SET DEFAULT nextval('public.material_logs_id_seq'::regclass);


--
-- Name: material_mutations id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.material_mutations ALTER COLUMN id SET DEFAULT nextval('public.material_mutations_id_seq'::regclass);


--
-- Name: material_pressures id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.material_pressures ALTER COLUMN id SET DEFAULT nextval('public.material_pressures_id_seq'::regclass);


--
-- Name: material_reactions id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.material_reactions ALTER COLUMN id SET DEFAULT nextval('public.material_reactions_id_seq'::regclass);


--
-- Name: materials id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.materials ALTER COLUMN id SET DEFAULT nextval('public.materials_id_seq'::regclass);


--
-- Name: migrations id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.migrations ALTER COLUMN id SET DEFAULT nextval('public.migrations_id_seq'::regclass);


--
-- Name: multiverses id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.multiverses ALTER COLUMN id SET DEFAULT nextval('public.multiverses_id_seq'::regclass);


--
-- Name: myth_scars id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.myth_scars ALTER COLUMN id SET DEFAULT nextval('public.myth_scars_id_seq'::regclass);


--
-- Name: myths id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.myths ALTER COLUMN id SET DEFAULT nextval('public.myths_id_seq'::regclass);


--
-- Name: narrative_edges id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.narrative_edges ALTER COLUMN id SET DEFAULT nextval('public.narrative_edges_id_seq'::regclass);


--
-- Name: narrative_feedback_signals id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.narrative_feedback_signals ALTER COLUMN id SET DEFAULT nextval('public.narrative_feedback_signals_id_seq'::regclass);


--
-- Name: narrative_jobs id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.narrative_jobs ALTER COLUMN id SET DEFAULT nextval('public.narrative_jobs_id_seq'::regclass);


--
-- Name: narrative_nodes id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.narrative_nodes ALTER COLUMN id SET DEFAULT nextval('public.narrative_nodes_id_seq'::regclass);


--
-- Name: narrative_series id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.narrative_series ALTER COLUMN id SET DEFAULT nextval('public.narrative_series_id_seq'::regclass);


--
-- Name: narrative_states id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.narrative_states ALTER COLUMN id SET DEFAULT nextval('public.narrative_states_id_seq'::regclass);


--
-- Name: narratives id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.narratives ALTER COLUMN id SET DEFAULT nextval('public.narratives_id_seq'::regclass);


--
-- Name: personal_access_tokens id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.personal_access_tokens ALTER COLUMN id SET DEFAULT nextval('public.personal_access_tokens_id_seq'::regclass);


--
-- Name: religions id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.religions ALTER COLUMN id SET DEFAULT nextval('public.religions_id_seq'::regclass);


--
-- Name: rule_proposals id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.rule_proposals ALTER COLUMN id SET DEFAULT nextval('public.rule_proposals_id_seq'::regclass);


--
-- Name: ruleset_combine_rules id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ruleset_combine_rules ALTER COLUMN id SET DEFAULT nextval('public.ruleset_combine_rules_id_seq'::regclass);


--
-- Name: schools id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.schools ALTER COLUMN id SET DEFAULT nextval('public.schools_id_seq'::regclass);


--
-- Name: serial_chapters id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.serial_chapters ALTER COLUMN id SET DEFAULT nextval('public.serial_chapters_id_seq'::regclass);


--
-- Name: simulation_tick_manifests id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.simulation_tick_manifests ALTER COLUMN id SET DEFAULT nextval('public.simulation_tick_manifests_id_seq'::regclass);


--
-- Name: skills id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.skills ALTER COLUMN id SET DEFAULT nextval('public.skills_id_seq'::regclass);


--
-- Name: social_contracts id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.social_contracts ALTER COLUMN id SET DEFAULT nextval('public.social_contracts_id_seq'::regclass);


--
-- Name: story_bibles id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.story_bibles ALTER COLUMN id SET DEFAULT nextval('public.story_bibles_id_seq'::regclass);


--
-- Name: supreme_entities id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.supreme_entities ALTER COLUMN id SET DEFAULT nextval('public.supreme_entities_id_seq'::regclass);


--
-- Name: technologies id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.technologies ALTER COLUMN id SET DEFAULT nextval('public.technologies_id_seq'::regclass);


--
-- Name: universe_achievements id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universe_achievements ALTER COLUMN id SET DEFAULT nextval('public.universe_achievements_id_seq'::regclass);


--
-- Name: universe_bridges id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universe_bridges ALTER COLUMN id SET DEFAULT nextval('public.universe_bridges_id_seq'::regclass);


--
-- Name: universe_histories id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universe_histories ALTER COLUMN id SET DEFAULT nextval('public.universe_histories_id_seq'::regclass);


--
-- Name: universe_interactions id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universe_interactions ALTER COLUMN id SET DEFAULT nextval('public.universe_interactions_id_seq'::regclass);


--
-- Name: universe_snapshots id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universe_snapshots ALTER COLUMN id SET DEFAULT nextval('public.universe_snapshots_id_seq'::regclass);


--
-- Name: universes id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universes ALTER COLUMN id SET DEFAULT nextval('public.universes_id_seq'::regclass);


--
-- Name: user_claims id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.user_claims ALTER COLUMN id SET DEFAULT nextval('public.user_claims_id_seq'::regclass);


--
-- Name: users id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.users ALTER COLUMN id SET DEFAULT nextval('public.users_id_seq'::regclass);


--
-- Name: visual_branches id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.visual_branches ALTER COLUMN id SET DEFAULT nextval('public.visual_branches_id_seq'::regclass);


--
-- Name: visual_mutations id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.visual_mutations ALTER COLUMN id SET DEFAULT nextval('public.visual_mutations_id_seq'::regclass);


--
-- Name: world_ruleset_runtime id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.world_ruleset_runtime ALTER COLUMN id SET DEFAULT nextval('public.world_ruleset_runtime_id_seq'::regclass);


--
-- Name: worlds id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.worlds ALTER COLUMN id SET DEFAULT nextval('public.worlds_id_seq'::regclass);


--
-- Name: achievements achievements_code_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.achievements
    ADD CONSTRAINT achievements_code_unique UNIQUE (code);


--
-- Name: achievements achievements_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.achievements
    ADD CONSTRAINT achievements_pkey PRIMARY KEY (id);


--
-- Name: actor_achievements actor_achievements_achievement_id_actor_id_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_achievements
    ADD CONSTRAINT actor_achievements_achievement_id_actor_id_unique UNIQUE (achievement_id, actor_id);


--
-- Name: actor_achievements actor_achievements_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_achievements
    ADD CONSTRAINT actor_achievements_pkey PRIMARY KEY (id);


--
-- Name: actor_beliefs actor_beliefs_actor_id_belief_id_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_beliefs
    ADD CONSTRAINT actor_beliefs_actor_id_belief_id_unique UNIQUE (actor_id, belief_id);


--
-- Name: actor_beliefs actor_beliefs_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_beliefs
    ADD CONSTRAINT actor_beliefs_pkey PRIMARY KEY (id);


--
-- Name: actor_causal_trajectory_beliefs actor_causal_trajectory_beliefs_actor_id_causal_trajectory_id_u; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_causal_trajectory_beliefs
    ADD CONSTRAINT actor_causal_trajectory_beliefs_actor_id_causal_trajectory_id_u UNIQUE (actor_id, causal_trajectory_id);


--
-- Name: actor_causal_trajectory_beliefs actor_causal_trajectory_beliefs_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_causal_trajectory_beliefs
    ADD CONSTRAINT actor_causal_trajectory_beliefs_pkey PRIMARY KEY (id);


--
-- Name: actor_events actor_events_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_events
    ADD CONSTRAINT actor_events_pkey PRIMARY KEY (id);


--
-- Name: actor_faction actor_faction_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_faction
    ADD CONSTRAINT actor_faction_pkey PRIMARY KEY (actor_id, faction_id);


--
-- Name: actor_mastery actor_mastery_actor_id_vocation_id_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_mastery
    ADD CONSTRAINT actor_mastery_actor_id_vocation_id_unique UNIQUE (actor_id, vocation_id);


--
-- Name: actor_mastery actor_mastery_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_mastery
    ADD CONSTRAINT actor_mastery_pkey PRIMARY KEY (id);


--
-- Name: actor_religion actor_religion_actor_id_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_religion
    ADD CONSTRAINT actor_religion_actor_id_unique UNIQUE (actor_id);


--
-- Name: actor_religion actor_religion_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_religion
    ADD CONSTRAINT actor_religion_pkey PRIMARY KEY (id);


--
-- Name: actor_technologies actor_technologies_actor_id_technology_id_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_technologies
    ADD CONSTRAINT actor_technologies_actor_id_technology_id_unique UNIQUE (actor_id, technology_id);


--
-- Name: actor_technologies actor_technologies_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_technologies
    ADD CONSTRAINT actor_technologies_pkey PRIMARY KEY (id);


--
-- Name: actors actors_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actors
    ADD CONSTRAINT actors_pkey PRIMARY KEY (id);


--
-- Name: agent_configs agent_configs_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.agent_configs
    ADD CONSTRAINT agent_configs_pkey PRIMARY KEY (id);


--
-- Name: agent_decisions agent_decisions_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.agent_decisions
    ADD CONSTRAINT agent_decisions_pkey PRIMARY KEY (id);


--
-- Name: ai_key_pool ai_key_pool_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ai_key_pool
    ADD CONSTRAINT ai_key_pool_pkey PRIMARY KEY (id);


--
-- Name: ai_logs ai_logs_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ai_logs
    ADD CONSTRAINT ai_logs_pkey PRIMARY KEY (id);


--
-- Name: ai_memories ai_memories_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ai_memories
    ADD CONSTRAINT ai_memories_pkey PRIMARY KEY (id);


--
-- Name: ai_provider_models ai_provider_models_model_name_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ai_provider_models
    ADD CONSTRAINT ai_provider_models_model_name_unique UNIQUE (model_name);


--
-- Name: ai_provider_models ai_provider_models_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ai_provider_models
    ADD CONSTRAINT ai_provider_models_pkey PRIMARY KEY (id);


--
-- Name: ai_provider_models ai_provider_models_provider_model_name_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ai_provider_models
    ADD CONSTRAINT ai_provider_models_provider_model_name_unique UNIQUE (provider, model_name);


--
-- Name: ai_settings ai_settings_key_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ai_settings
    ADD CONSTRAINT ai_settings_key_unique UNIQUE (key);


--
-- Name: ai_settings ai_settings_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ai_settings
    ADD CONSTRAINT ai_settings_pkey PRIMARY KEY (id);


--
-- Name: arena_batches arena_batches_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.arena_batches
    ADD CONSTRAINT arena_batches_pkey PRIMARY KEY (id);


--
-- Name: artifacts artifacts_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.artifacts
    ADD CONSTRAINT artifacts_pkey PRIMARY KEY (id);


--
-- Name: attractor_instances attractor_instances_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.attractor_instances
    ADD CONSTRAINT attractor_instances_pkey PRIMARY KEY (id);


--
-- Name: attractor_spawn_rules attractor_spawn_rules_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.attractor_spawn_rules
    ADD CONSTRAINT attractor_spawn_rules_pkey PRIMARY KEY (id);


--
-- Name: beliefs beliefs_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.beliefs
    ADD CONSTRAINT beliefs_pkey PRIMARY KEY (id);


--
-- Name: branch_events branch_events_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.branch_events
    ADD CONSTRAINT branch_events_pkey PRIMARY KEY (id);


--
-- Name: cache_locks cache_locks_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.cache_locks
    ADD CONSTRAINT cache_locks_pkey PRIMARY KEY (key);


--
-- Name: cache cache_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.cache
    ADD CONSTRAINT cache_pkey PRIMARY KEY (key);


--
-- Name: calibration_benchmarks calibration_benchmarks_key_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.calibration_benchmarks
    ADD CONSTRAINT calibration_benchmarks_key_unique UNIQUE (key);


--
-- Name: calibration_benchmarks calibration_benchmarks_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.calibration_benchmarks
    ADD CONSTRAINT calibration_benchmarks_pkey PRIMARY KEY (id);


--
-- Name: causal_trajectories causal_trajectories_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.causal_trajectories
    ADD CONSTRAINT causal_trajectories_pkey PRIMARY KEY (id);


--
-- Name: chronicles chronicles_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.chronicles
    ADD CONSTRAINT chronicles_pkey PRIMARY KEY (id);


--
-- Name: civilization_attractors civilization_attractors_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.civilization_attractors
    ADD CONSTRAINT civilization_attractors_pkey PRIMARY KEY (id);


--
-- Name: civilization_policies civilization_policies_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.civilization_policies
    ADD CONSTRAINT civilization_policies_pkey PRIMARY KEY (id);


--
-- Name: civilizations_history civilizations_history_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.civilizations_history
    ADD CONSTRAINT civilizations_history_pkey PRIMARY KEY (id);


--
-- Name: civilizations civilizations_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.civilizations
    ADD CONSTRAINT civilizations_pkey PRIMARY KEY (id);


--
-- Name: cultural_artifacts cultural_artifacts_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.cultural_artifacts
    ADD CONSTRAINT cultural_artifacts_pkey PRIMARY KEY (id);


--
-- Name: demiurges demiurges_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.demiurges
    ADD CONSTRAINT demiurges_pkey PRIMARY KEY (id);


--
-- Name: diplomatic_treaties diplomatic_treaties_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.diplomatic_treaties
    ADD CONSTRAINT diplomatic_treaties_pkey PRIMARY KEY (id);


--
-- Name: discovered_axioms discovered_axioms_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.discovered_axioms
    ADD CONSTRAINT discovered_axioms_pkey PRIMARY KEY (id);


--
-- Name: epochs epochs_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.epochs
    ADD CONSTRAINT epochs_pkey PRIMARY KEY (id);


--
-- Name: eras eras_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.eras
    ADD CONSTRAINT eras_pkey PRIMARY KEY (id);


--
-- Name: event_triggers event_triggers_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.event_triggers
    ADD CONSTRAINT event_triggers_pkey PRIMARY KEY (id);


--
-- Name: extradimensional_relics extradimensional_relics_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.extradimensional_relics
    ADD CONSTRAINT extradimensional_relics_pkey PRIMARY KEY (id);


--
-- Name: faction_relations faction_relations_from_faction_id_to_faction_id_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.faction_relations
    ADD CONSTRAINT faction_relations_from_faction_id_to_faction_id_unique UNIQUE (from_faction_id, to_faction_id);


--
-- Name: faction_relations faction_relations_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.faction_relations
    ADD CONSTRAINT faction_relations_pkey PRIMARY KEY (id);


--
-- Name: faction_technologies faction_technologies_faction_id_technology_id_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.faction_technologies
    ADD CONSTRAINT faction_technologies_faction_id_technology_id_unique UNIQUE (faction_id, technology_id);


--
-- Name: faction_technologies faction_technologies_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.faction_technologies
    ADD CONSTRAINT faction_technologies_pkey PRIMARY KEY (id);


--
-- Name: factions factions_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.factions
    ADD CONSTRAINT factions_pkey PRIMARY KEY (id);


--
-- Name: failed_jobs failed_jobs_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.failed_jobs
    ADD CONSTRAINT failed_jobs_pkey PRIMARY KEY (id);


--
-- Name: failed_jobs failed_jobs_uuid_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.failed_jobs
    ADD CONSTRAINT failed_jobs_uuid_unique UNIQUE (uuid);


--
-- Name: fitness_snapshots fitness_snapshots_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.fitness_snapshots
    ADD CONSTRAINT fitness_snapshots_pkey PRIMARY KEY (id);


--
-- Name: flavor_texts flavor_texts_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.flavor_texts
    ADD CONSTRAINT flavor_texts_pkey PRIMARY KEY (id);


--
-- Name: historian_profiles historian_profiles_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.historian_profiles
    ADD CONSTRAINT historian_profiles_pkey PRIMARY KEY (id);


--
-- Name: historical_facts historical_facts_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.historical_facts
    ADD CONSTRAINT historical_facts_pkey PRIMARY KEY (id);


--
-- Name: ideas ideas_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ideas
    ADD CONSTRAINT ideas_pkey PRIMARY KEY (id);


--
-- Name: institution_leaders institution_leaders_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.institution_leaders
    ADD CONSTRAINT institution_leaders_pkey PRIMARY KEY (id);


--
-- Name: institutional_entities institutional_entities_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.institutional_entities
    ADD CONSTRAINT institutional_entities_pkey PRIMARY KEY (id);


--
-- Name: job_batches job_batches_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.job_batches
    ADD CONSTRAINT job_batches_pkey PRIMARY KEY (id);


--
-- Name: jobs jobs_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.jobs
    ADD CONSTRAINT jobs_pkey PRIMARY KEY (id);


--
-- Name: legacy_vaults legacy_vaults_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.legacy_vaults
    ADD CONSTRAINT legacy_vaults_pkey PRIMARY KEY (id);


--
-- Name: legendary_agents legendary_agents_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.legendary_agents
    ADD CONSTRAINT legendary_agents_pkey PRIMARY KEY (id);


--
-- Name: legends legends_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.legends
    ADD CONSTRAINT legends_pkey PRIMARY KEY (id);


--
-- Name: material_instances material_instances_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.material_instances
    ADD CONSTRAINT material_instances_pkey PRIMARY KEY (id);


--
-- Name: material_logs material_logs_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.material_logs
    ADD CONSTRAINT material_logs_pkey PRIMARY KEY (id);


--
-- Name: material_mutations material_mutations_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.material_mutations
    ADD CONSTRAINT material_mutations_pkey PRIMARY KEY (id);


--
-- Name: material_pressures material_pressures_material_id_vector_key_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.material_pressures
    ADD CONSTRAINT material_pressures_material_id_vector_key_unique UNIQUE (material_id, vector_key);


--
-- Name: material_pressures material_pressures_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.material_pressures
    ADD CONSTRAINT material_pressures_pkey PRIMARY KEY (id);


--
-- Name: material_reactions material_reactions_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.material_reactions
    ADD CONSTRAINT material_reactions_pkey PRIMARY KEY (id);


--
-- Name: material_reactions material_reactions_slug_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.material_reactions
    ADD CONSTRAINT material_reactions_slug_unique UNIQUE (slug);


--
-- Name: materials materials_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.materials
    ADD CONSTRAINT materials_pkey PRIMARY KEY (id);


--
-- Name: materials materials_slug_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.materials
    ADD CONSTRAINT materials_slug_unique UNIQUE (slug);


--
-- Name: migrations migrations_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.migrations
    ADD CONSTRAINT migrations_pkey PRIMARY KEY (id);


--
-- Name: multiverses multiverses_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.multiverses
    ADD CONSTRAINT multiverses_pkey PRIMARY KEY (id);


--
-- Name: multiverses multiverses_slug_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.multiverses
    ADD CONSTRAINT multiverses_slug_unique UNIQUE (slug);


--
-- Name: myth_scars myth_scars_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.myth_scars
    ADD CONSTRAINT myth_scars_pkey PRIMARY KEY (id);


--
-- Name: myths myths_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.myths
    ADD CONSTRAINT myths_pkey PRIMARY KEY (id);


--
-- Name: narrative_edges narrative_edges_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.narrative_edges
    ADD CONSTRAINT narrative_edges_pkey PRIMARY KEY (id);


--
-- Name: narrative_feedback_signals narrative_feedback_signals_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.narrative_feedback_signals
    ADD CONSTRAINT narrative_feedback_signals_pkey PRIMARY KEY (id);


--
-- Name: narrative_jobs narrative_jobs_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.narrative_jobs
    ADD CONSTRAINT narrative_jobs_pkey PRIMARY KEY (id);


--
-- Name: narrative_nodes narrative_nodes_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.narrative_nodes
    ADD CONSTRAINT narrative_nodes_pkey PRIMARY KEY (id);


--
-- Name: narrative_series narrative_series_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.narrative_series
    ADD CONSTRAINT narrative_series_pkey PRIMARY KEY (id);


--
-- Name: narrative_series narrative_series_slug_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.narrative_series
    ADD CONSTRAINT narrative_series_slug_unique UNIQUE (slug);


--
-- Name: narrative_states narrative_states_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.narrative_states
    ADD CONSTRAINT narrative_states_pkey PRIMARY KEY (id);


--
-- Name: narratives narratives_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.narratives
    ADD CONSTRAINT narratives_pkey PRIMARY KEY (id);


--
-- Name: password_reset_tokens password_reset_tokens_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.password_reset_tokens
    ADD CONSTRAINT password_reset_tokens_pkey PRIMARY KEY (email);


--
-- Name: personal_access_tokens personal_access_tokens_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.personal_access_tokens
    ADD CONSTRAINT personal_access_tokens_pkey PRIMARY KEY (id);


--
-- Name: personal_access_tokens personal_access_tokens_token_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.personal_access_tokens
    ADD CONSTRAINT personal_access_tokens_token_unique UNIQUE (token);


--
-- Name: religions religions_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.religions
    ADD CONSTRAINT religions_pkey PRIMARY KEY (id);


--
-- Name: rule_proposals rule_proposals_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.rule_proposals
    ADD CONSTRAINT rule_proposals_pkey PRIMARY KEY (id);


--
-- Name: ruleset_combine_rules ruleset_combine_rules_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ruleset_combine_rules
    ADD CONSTRAINT ruleset_combine_rules_pkey PRIMARY KEY (id);


--
-- Name: ruleset_definitions ruleset_definitions_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ruleset_definitions
    ADD CONSTRAINT ruleset_definitions_pkey PRIMARY KEY (id);


--
-- Name: ruleset_tiers ruleset_tiers_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ruleset_tiers
    ADD CONSTRAINT ruleset_tiers_pkey PRIMARY KEY (tier);


--
-- Name: schools schools_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.schools
    ADD CONSTRAINT schools_pkey PRIMARY KEY (id);


--
-- Name: serial_chapters serial_chapters_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.serial_chapters
    ADD CONSTRAINT serial_chapters_pkey PRIMARY KEY (id);


--
-- Name: sessions sessions_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.sessions
    ADD CONSTRAINT sessions_pkey PRIMARY KEY (id);


--
-- Name: simulation_tick_manifests simulation_tick_manifests_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.simulation_tick_manifests
    ADD CONSTRAINT simulation_tick_manifests_pkey PRIMARY KEY (id);


--
-- Name: skills skills_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.skills
    ADD CONSTRAINT skills_pkey PRIMARY KEY (id);


--
-- Name: social_contracts social_contracts_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.social_contracts
    ADD CONSTRAINT social_contracts_pkey PRIMARY KEY (id);


--
-- Name: story_bibles story_bibles_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.story_bibles
    ADD CONSTRAINT story_bibles_pkey PRIMARY KEY (id);


--
-- Name: supreme_entities supreme_entities_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.supreme_entities
    ADD CONSTRAINT supreme_entities_pkey PRIMARY KEY (id);


--
-- Name: technologies technologies_code_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.technologies
    ADD CONSTRAINT technologies_code_unique UNIQUE (code);


--
-- Name: technologies technologies_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.technologies
    ADD CONSTRAINT technologies_pkey PRIMARY KEY (id);


--
-- Name: universe_bridges unique_universe_bridge; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universe_bridges
    ADD CONSTRAINT unique_universe_bridge UNIQUE (source_universe_id, target_universe_id);


--
-- Name: universe_achievements universe_achievements_achievement_id_universe_id_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universe_achievements
    ADD CONSTRAINT universe_achievements_achievement_id_universe_id_unique UNIQUE (achievement_id, universe_id);


--
-- Name: universe_achievements universe_achievements_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universe_achievements
    ADD CONSTRAINT universe_achievements_pkey PRIMARY KEY (id);


--
-- Name: universe_bridges universe_bridges_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universe_bridges
    ADD CONSTRAINT universe_bridges_pkey PRIMARY KEY (id);


--
-- Name: universe_decision_models universe_decision_models_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universe_decision_models
    ADD CONSTRAINT universe_decision_models_pkey PRIMARY KEY (id);


--
-- Name: universe_histories universe_histories_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universe_histories
    ADD CONSTRAINT universe_histories_pkey PRIMARY KEY (id);


--
-- Name: universe_interactions universe_interactions_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universe_interactions
    ADD CONSTRAINT universe_interactions_pkey PRIMARY KEY (id);


--
-- Name: universe_snapshots universe_snapshots_universe_id_tick_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universe_snapshots
    ADD CONSTRAINT universe_snapshots_universe_id_tick_unique UNIQUE (universe_id, tick);


--
-- Name: universes universes_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universes
    ADD CONSTRAINT universes_pkey PRIMARY KEY (id);


--
-- Name: user_claims user_claims_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.user_claims
    ADD CONSTRAINT user_claims_pkey PRIMARY KEY (id);


--
-- Name: user_claims user_claims_user_id_achievement_id_universe_id_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.user_claims
    ADD CONSTRAINT user_claims_user_id_achievement_id_universe_id_unique UNIQUE (user_id, achievement_id, universe_id);


--
-- Name: users users_email_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.users
    ADD CONSTRAINT users_email_unique UNIQUE (email);


--
-- Name: users users_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.users
    ADD CONSTRAINT users_pkey PRIMARY KEY (id);


--
-- Name: visual_branches visual_branches_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.visual_branches
    ADD CONSTRAINT visual_branches_pkey PRIMARY KEY (id);


--
-- Name: visual_mutations visual_mutations_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.visual_mutations
    ADD CONSTRAINT visual_mutations_pkey PRIMARY KEY (id);


--
-- Name: vocation_definitions vocation_definitions_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.vocation_definitions
    ADD CONSTRAINT vocation_definitions_pkey PRIMARY KEY (id);


--
-- Name: world_events world_events_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.world_events
    ADD CONSTRAINT world_events_pkey PRIMARY KEY (id);


--
-- Name: world_ruleset_runtime world_ruleset_runtime_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.world_ruleset_runtime
    ADD CONSTRAINT world_ruleset_runtime_pkey PRIMARY KEY (id);


--
-- Name: worlds worlds_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.worlds
    ADD CONSTRAINT worlds_pkey PRIMARY KEY (id);


--
-- Name: worlds worlds_slug_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.worlds
    ADD CONSTRAINT worlds_slug_unique UNIQUE (slug);


--
-- Name: achievements_category_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX achievements_category_index ON public.achievements USING btree (category);


--
-- Name: achievements_code_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX achievements_code_index ON public.achievements USING btree (code);


--
-- Name: achievements_rarity_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX achievements_rarity_index ON public.achievements USING btree (rarity);


--
-- Name: actor_events_actor_id_tick_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX actor_events_actor_id_tick_index ON public.actor_events USING btree (actor_id, tick);


--
-- Name: actors_lineage_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX actors_lineage_id_index ON public.actors USING btree (lineage_id);


--
-- Name: actors_universe_id_birth_tick_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX actors_universe_id_birth_tick_index ON public.actors USING btree (universe_id, birth_tick);


--
-- Name: actors_universe_id_is_alive_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX actors_universe_id_is_alive_index ON public.actors USING btree (universe_id, is_alive);


--
-- Name: agent_decisions_actor_id_tick_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX agent_decisions_actor_id_tick_index ON public.agent_decisions USING btree (actor_id, tick);


--
-- Name: agent_decisions_universe_id_tick_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX agent_decisions_universe_id_tick_index ON public.agent_decisions USING btree (universe_id, tick);


--
-- Name: ai_key_pool_provider_status_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ai_key_pool_provider_status_index ON public.ai_key_pool USING btree (provider, status);


--
-- Name: ai_logs_driver_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ai_logs_driver_index ON public.ai_logs USING btree (driver);


--
-- Name: ai_logs_feature_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ai_logs_feature_index ON public.ai_logs USING btree (feature);


--
-- Name: ai_logs_model_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ai_logs_model_index ON public.ai_logs USING btree (model);


--
-- Name: ai_logs_status_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ai_logs_status_index ON public.ai_logs USING btree (status);


--
-- Name: ai_memories_expires_at_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ai_memories_expires_at_index ON public.ai_memories USING btree (expires_at);


--
-- Name: ai_memories_universe_id_category_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ai_memories_universe_id_category_index ON public.ai_memories USING btree (universe_id, category);


--
-- Name: ai_memories_universe_id_content_hash_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ai_memories_universe_id_content_hash_index ON public.ai_memories USING btree (universe_id, content_hash);


--
-- Name: ai_memories_universe_id_scope_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ai_memories_universe_id_scope_index ON public.ai_memories USING btree (universe_id, scope);


--
-- Name: ai_memories_universe_id_tick_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ai_memories_universe_id_tick_index ON public.ai_memories USING btree (universe_id, tick);


--
-- Name: ai_provider_models_provider_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ai_provider_models_provider_index ON public.ai_provider_models USING btree (provider);


--
-- Name: artifacts_universe_id_artifact_type_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX artifacts_universe_id_artifact_type_index ON public.artifacts USING btree (universe_id, artifact_type);


--
-- Name: artifacts_universe_id_creator_actor_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX artifacts_universe_id_creator_actor_id_index ON public.artifacts USING btree (universe_id, creator_actor_id);


--
-- Name: artifacts_universe_id_tick_created_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX artifacts_universe_id_tick_created_index ON public.artifacts USING btree (universe_id, tick_created);


--
-- Name: attractor_instances_universe_id_created_tick_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX attractor_instances_universe_id_created_tick_index ON public.attractor_instances USING btree (universe_id, created_tick);


--
-- Name: cache_expiration_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX cache_expiration_index ON public.cache USING btree (expiration);


--
-- Name: cache_locks_expiration_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX cache_locks_expiration_index ON public.cache_locks USING btree (expiration);


--
-- Name: chronicles_world_event_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX chronicles_world_event_id_index ON public.chronicles USING btree (world_event_id);


--
-- Name: civilization_policies_arena_batch_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX civilization_policies_arena_batch_id_index ON public.civilization_policies USING btree (arena_batch_id);


--
-- Name: cultural_artifacts_author_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX cultural_artifacts_author_id_index ON public.cultural_artifacts USING btree (author_id);


--
-- Name: cultural_artifacts_civ_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX cultural_artifacts_civ_id_index ON public.cultural_artifacts USING btree (civ_id);


--
-- Name: cultural_artifacts_universe_id_is_active_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX cultural_artifacts_universe_id_is_active_index ON public.cultural_artifacts USING btree (universe_id, is_active);


--
-- Name: diplomatic_treaties_universe_id_is_active_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX diplomatic_treaties_universe_id_is_active_index ON public.diplomatic_treaties USING btree (universe_id, is_active);


--
-- Name: fitness_snapshots_arena_batch_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX fitness_snapshots_arena_batch_id_index ON public.fitness_snapshots USING btree (arena_batch_id);


--
-- Name: fitness_snapshots_universe_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX fitness_snapshots_universe_id_index ON public.fitness_snapshots USING btree (universe_id);


--
-- Name: fitness_snapshots_universe_id_tick_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX fitness_snapshots_universe_id_tick_index ON public.fitness_snapshots USING btree (universe_id, tick);


--
-- Name: historical_facts_category_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX historical_facts_category_index ON public.historical_facts USING btree (category);


--
-- Name: historical_facts_civilization_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX historical_facts_civilization_id_index ON public.historical_facts USING btree (civilization_id);


--
-- Name: historical_facts_tick_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX historical_facts_tick_index ON public.historical_facts USING btree (tick);


--
-- Name: historical_facts_universe_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX historical_facts_universe_id_index ON public.historical_facts USING btree (universe_id);


--
-- Name: historical_facts_world_event_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX historical_facts_world_event_id_index ON public.historical_facts USING btree (world_event_id);


--
-- Name: historical_facts_zone_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX historical_facts_zone_id_index ON public.historical_facts USING btree (zone_id);


--
-- Name: ideas_universe_id_origin_actor_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ideas_universe_id_origin_actor_id_index ON public.ideas USING btree (universe_id, origin_actor_id);


--
-- Name: idx_civ_culture; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_civ_culture ON public.cultural_artifacts USING btree (universe_id, civ_id, type);


--
-- Name: idx_civ_pair; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_civ_pair ON public.diplomatic_treaties USING btree (universe_id, source_civ_id, target_civ_id);


--
-- Name: institution_leaders_institution_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX institution_leaders_institution_id_index ON public.institution_leaders USING btree (institution_id);


--
-- Name: jobs_queue_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX jobs_queue_index ON public.jobs USING btree (queue);


--
-- laravel-rust 0.2 polls jobs by (queue, id). The PHP columns stay integers
-- (issue #424). This index is additive and does not replace jobs_queue_index.
--

CREATE INDEX jobs_queue_id_index ON public.jobs USING btree (queue, id);


--
-- Name: material_instances_universe_id_lifecycle_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX material_instances_universe_id_lifecycle_index ON public.material_instances USING btree (universe_id, lifecycle);


--
-- Name: narrative_edges_edge_type_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX narrative_edges_edge_type_index ON public.narrative_edges USING btree (edge_type);


--
-- Name: narrative_edges_from_node_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX narrative_edges_from_node_id_index ON public.narrative_edges USING btree (from_node_id);


--
-- Name: narrative_edges_perspective_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX narrative_edges_perspective_index ON public.narrative_edges USING btree (perspective);


--
-- Name: narrative_edges_to_node_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX narrative_edges_to_node_id_index ON public.narrative_edges USING btree (to_node_id);


--
-- Name: narrative_feedback_signals_universe_id_apply_at_tick_status_ind; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX narrative_feedback_signals_universe_id_apply_at_tick_status_ind ON public.narrative_feedback_signals USING btree (universe_id, apply_at_tick, status);


--
-- Name: narrative_nodes_node_type_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX narrative_nodes_node_type_index ON public.narrative_nodes USING btree (node_type);


--
-- Name: narrative_nodes_ref_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX narrative_nodes_ref_id_index ON public.narrative_nodes USING btree (ref_id);


--
-- Name: narrative_nodes_ref_type_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX narrative_nodes_ref_type_index ON public.narrative_nodes USING btree (ref_type);


--
-- Name: narrative_nodes_universe_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX narrative_nodes_universe_id_index ON public.narrative_nodes USING btree (universe_id);


--
-- Name: narrative_states_universe_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX narrative_states_universe_id_index ON public.narrative_states USING btree (universe_id);


--
-- Name: narratives_is_active_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX narratives_is_active_index ON public.narratives USING btree (is_active);


--
-- Name: narratives_tick_born_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX narratives_tick_born_index ON public.narratives USING btree (tick_born);


--
-- Name: narratives_universe_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX narratives_universe_id_index ON public.narratives USING btree (universe_id);


--
-- Name: personal_access_tokens_expires_at_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX personal_access_tokens_expires_at_index ON public.personal_access_tokens USING btree (expires_at);


--
-- Name: personal_access_tokens_tokenable_type_tokenable_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX personal_access_tokens_tokenable_type_tokenable_id_index ON public.personal_access_tokens USING btree (tokenable_type, tokenable_id);


--
-- Name: rule_proposals_universe_id_tick_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX rule_proposals_universe_id_tick_index ON public.rule_proposals USING btree (universe_id, tick);


--
-- Name: schools_universe_id_idea_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX schools_universe_id_idea_id_index ON public.schools USING btree (universe_id, idea_id);


--
-- Name: sessions_last_activity_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX sessions_last_activity_index ON public.sessions USING btree (last_activity);


--
-- Name: sessions_user_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX sessions_user_id_index ON public.sessions USING btree (user_id);


--
-- Name: simulation_tick_manifests_universe_id_tick_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX simulation_tick_manifests_universe_id_tick_index ON public.simulation_tick_manifests USING btree (universe_id, tick);


--
-- Name: social_contracts_universe_id_type_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX social_contracts_universe_id_type_index ON public.social_contracts USING btree (universe_id, type);


--
-- Name: universe_decision_models_policy_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX universe_decision_models_policy_id_index ON public.universe_decision_models USING btree (policy_id);


--
-- Name: universe_decision_models_universe_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX universe_decision_models_universe_id_index ON public.universe_decision_models USING btree (universe_id);


--
-- Name: universe_interactions_universe_a_id_interaction_type_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX universe_interactions_universe_a_id_interaction_type_index ON public.universe_interactions USING btree (universe_a_id, interaction_type);


--
-- Name: universe_snapshots_tick_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX universe_snapshots_tick_idx ON public.universe_snapshots USING btree (tick DESC);


--
-- Name: universe_snapshots_universe_id_schema_version_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX universe_snapshots_universe_id_schema_version_index ON public.universe_snapshots USING btree (universe_id, schema_version);


--
-- Name: universes_arena_batch_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX universes_arena_batch_id_index ON public.universes USING btree (arena_batch_id);


--
-- Name: universes_arena_status_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX universes_arena_status_index ON public.universes USING btree (arena_status);


--
-- Name: universes_saga_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX universes_saga_id_index ON public.universes USING btree (saga_id);


--
-- Name: user_claims_user_id_universe_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX user_claims_user_id_universe_id_index ON public.user_claims USING btree (user_id, universe_id);


--
-- Name: world_events_parent_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX world_events_parent_id_index ON public.world_events USING btree (parent_id);


--
-- Name: world_events_tick_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX world_events_tick_index ON public.world_events USING btree (tick);


--
-- Name: world_events_type_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX world_events_type_index ON public.world_events USING btree (type);


--
-- Name: world_events_universe_id_index; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX world_events_universe_id_index ON public.world_events USING btree (universe_id);


--
-- Name: actor_achievements actor_achievements_achievement_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_achievements
    ADD CONSTRAINT actor_achievements_achievement_id_foreign FOREIGN KEY (achievement_id) REFERENCES public.achievements(id) ON DELETE CASCADE;


--
-- Name: actor_achievements actor_achievements_actor_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_achievements
    ADD CONSTRAINT actor_achievements_actor_id_foreign FOREIGN KEY (actor_id) REFERENCES public.actors(id) ON DELETE CASCADE;


--
-- Name: actor_beliefs actor_beliefs_actor_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_beliefs
    ADD CONSTRAINT actor_beliefs_actor_id_foreign FOREIGN KEY (actor_id) REFERENCES public.actors(id) ON DELETE CASCADE;


--
-- Name: actor_beliefs actor_beliefs_belief_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_beliefs
    ADD CONSTRAINT actor_beliefs_belief_id_foreign FOREIGN KEY (belief_id) REFERENCES public.beliefs(id) ON DELETE CASCADE;


--
-- Name: actor_causal_trajectory_beliefs actor_causal_trajectory_beliefs_actor_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_causal_trajectory_beliefs
    ADD CONSTRAINT actor_causal_trajectory_beliefs_actor_id_foreign FOREIGN KEY (actor_id) REFERENCES public.actors(id) ON DELETE CASCADE;


--
-- Name: actor_causal_trajectory_beliefs actor_causal_trajectory_beliefs_causal_trajectory_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_causal_trajectory_beliefs
    ADD CONSTRAINT actor_causal_trajectory_beliefs_causal_trajectory_id_foreign FOREIGN KEY (causal_trajectory_id) REFERENCES public.causal_trajectories(id) ON DELETE CASCADE;


--
-- Name: actor_events actor_events_actor_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_events
    ADD CONSTRAINT actor_events_actor_id_foreign FOREIGN KEY (actor_id) REFERENCES public.actors(id) ON DELETE CASCADE;


--
-- Name: actor_faction actor_faction_actor_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_faction
    ADD CONSTRAINT actor_faction_actor_id_foreign FOREIGN KEY (actor_id) REFERENCES public.actors(id) ON DELETE CASCADE;


--
-- Name: actor_faction actor_faction_faction_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_faction
    ADD CONSTRAINT actor_faction_faction_id_foreign FOREIGN KEY (faction_id) REFERENCES public.factions(id) ON DELETE CASCADE;


--
-- Name: actor_mastery actor_mastery_actor_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_mastery
    ADD CONSTRAINT actor_mastery_actor_id_foreign FOREIGN KEY (actor_id) REFERENCES public.actors(id) ON DELETE CASCADE;


--
-- Name: actor_mastery actor_mastery_vocation_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_mastery
    ADD CONSTRAINT actor_mastery_vocation_id_foreign FOREIGN KEY (vocation_id) REFERENCES public.vocation_definitions(id) ON DELETE CASCADE;


--
-- Name: actor_religion actor_religion_actor_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_religion
    ADD CONSTRAINT actor_religion_actor_id_foreign FOREIGN KEY (actor_id) REFERENCES public.actors(id) ON DELETE CASCADE;


--
-- Name: actor_religion actor_religion_religion_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_religion
    ADD CONSTRAINT actor_religion_religion_id_foreign FOREIGN KEY (religion_id) REFERENCES public.religions(id) ON DELETE CASCADE;


--
-- Name: actor_technologies actor_technologies_actor_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_technologies
    ADD CONSTRAINT actor_technologies_actor_id_foreign FOREIGN KEY (actor_id) REFERENCES public.actors(id) ON DELETE CASCADE;


--
-- Name: actor_technologies actor_technologies_technology_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actor_technologies
    ADD CONSTRAINT actor_technologies_technology_id_foreign FOREIGN KEY (technology_id) REFERENCES public.technologies(id) ON DELETE CASCADE;


--
-- Name: actors actors_parent_actor_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actors
    ADD CONSTRAINT actors_parent_actor_id_foreign FOREIGN KEY (parent_actor_id) REFERENCES public.actors(id) ON DELETE SET NULL;


--
-- Name: actors actors_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.actors
    ADD CONSTRAINT actors_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: agent_configs agent_configs_historian_profile_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.agent_configs
    ADD CONSTRAINT agent_configs_historian_profile_id_foreign FOREIGN KEY (historian_profile_id) REFERENCES public.historian_profiles(id) ON DELETE SET NULL;


--
-- Name: agent_decisions agent_decisions_actor_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.agent_decisions
    ADD CONSTRAINT agent_decisions_actor_id_foreign FOREIGN KEY (actor_id) REFERENCES public.actors(id) ON DELETE CASCADE;


--
-- Name: agent_decisions agent_decisions_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.agent_decisions
    ADD CONSTRAINT agent_decisions_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: artifacts artifacts_creator_actor_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.artifacts
    ADD CONSTRAINT artifacts_creator_actor_id_foreign FOREIGN KEY (creator_actor_id) REFERENCES public.actors(id) ON DELETE SET NULL;


--
-- Name: artifacts artifacts_institution_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.artifacts
    ADD CONSTRAINT artifacts_institution_id_foreign FOREIGN KEY (institution_id) REFERENCES public.institutional_entities(id) ON DELETE SET NULL;


--
-- Name: artifacts artifacts_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.artifacts
    ADD CONSTRAINT artifacts_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: attractor_instances attractor_instances_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.attractor_instances
    ADD CONSTRAINT attractor_instances_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: branch_events branch_events_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.branch_events
    ADD CONSTRAINT branch_events_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: causal_trajectories causal_trajectories_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.causal_trajectories
    ADD CONSTRAINT causal_trajectories_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: chronicles chronicles_actor_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.chronicles
    ADD CONSTRAINT chronicles_actor_id_foreign FOREIGN KEY (actor_id) REFERENCES public.actors(id) ON DELETE SET NULL;


--
-- Name: chronicles chronicles_parent_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.chronicles
    ADD CONSTRAINT chronicles_parent_id_foreign FOREIGN KEY (parent_id) REFERENCES public.chronicles(id) ON DELETE SET NULL;


--
-- Name: chronicles chronicles_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.chronicles
    ADD CONSTRAINT chronicles_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: civilizations civilizations_dominant_religion_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.civilizations
    ADD CONSTRAINT civilizations_dominant_religion_id_foreign FOREIGN KEY (dominant_religion_id) REFERENCES public.religions(id) ON DELETE SET NULL;


--
-- Name: civilizations_history civilizations_history_civilization_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.civilizations_history
    ADD CONSTRAINT civilizations_history_civilization_id_foreign FOREIGN KEY (civilization_id) REFERENCES public.civilizations(id) ON DELETE CASCADE;


--
-- Name: civilizations civilizations_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.civilizations
    ADD CONSTRAINT civilizations_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: cultural_artifacts cultural_artifacts_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.cultural_artifacts
    ADD CONSTRAINT cultural_artifacts_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: diplomatic_treaties diplomatic_treaties_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.diplomatic_treaties
    ADD CONSTRAINT diplomatic_treaties_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: discovered_axioms discovered_axioms_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.discovered_axioms
    ADD CONSTRAINT discovered_axioms_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: epochs epochs_world_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.epochs
    ADD CONSTRAINT epochs_world_id_foreign FOREIGN KEY (world_id) REFERENCES public.worlds(id) ON DELETE CASCADE;


--
-- Name: eras eras_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.eras
    ADD CONSTRAINT eras_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: extradimensional_relics extradimensional_relics_world_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.extradimensional_relics
    ADD CONSTRAINT extradimensional_relics_world_id_foreign FOREIGN KEY (world_id) REFERENCES public.worlds(id) ON DELETE CASCADE;


--
-- Name: faction_relations faction_relations_from_faction_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.faction_relations
    ADD CONSTRAINT faction_relations_from_faction_id_foreign FOREIGN KEY (from_faction_id) REFERENCES public.factions(id) ON DELETE CASCADE;


--
-- Name: faction_relations faction_relations_to_faction_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.faction_relations
    ADD CONSTRAINT faction_relations_to_faction_id_foreign FOREIGN KEY (to_faction_id) REFERENCES public.factions(id) ON DELETE CASCADE;


--
-- Name: faction_technologies faction_technologies_faction_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.faction_technologies
    ADD CONSTRAINT faction_technologies_faction_id_foreign FOREIGN KEY (faction_id) REFERENCES public.factions(id) ON DELETE CASCADE;


--
-- Name: faction_technologies faction_technologies_technology_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.faction_technologies
    ADD CONSTRAINT faction_technologies_technology_id_foreign FOREIGN KEY (technology_id) REFERENCES public.technologies(id) ON DELETE CASCADE;


--
-- Name: factions factions_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.factions
    ADD CONSTRAINT factions_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: historical_facts historical_facts_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.historical_facts
    ADD CONSTRAINT historical_facts_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: ideas ideas_artifact_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ideas
    ADD CONSTRAINT ideas_artifact_id_foreign FOREIGN KEY (artifact_id) REFERENCES public.artifacts(id) ON DELETE SET NULL;


--
-- Name: ideas ideas_origin_actor_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ideas
    ADD CONSTRAINT ideas_origin_actor_id_foreign FOREIGN KEY (origin_actor_id) REFERENCES public.actors(id) ON DELETE SET NULL;


--
-- Name: ideas ideas_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ideas
    ADD CONSTRAINT ideas_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: institution_leaders institution_leaders_actor_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.institution_leaders
    ADD CONSTRAINT institution_leaders_actor_id_foreign FOREIGN KEY (actor_id) REFERENCES public.actors(id) ON DELETE CASCADE;


--
-- Name: institution_leaders institution_leaders_institution_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.institution_leaders
    ADD CONSTRAINT institution_leaders_institution_id_foreign FOREIGN KEY (institution_id) REFERENCES public.institutional_entities(id) ON DELETE CASCADE;


--
-- Name: institutional_entities institutional_entities_civilization_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.institutional_entities
    ADD CONSTRAINT institutional_entities_civilization_id_foreign FOREIGN KEY (civilization_id) REFERENCES public.civilizations(id) ON DELETE SET NULL;


--
-- Name: institutional_entities institutional_entities_founder_actor_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.institutional_entities
    ADD CONSTRAINT institutional_entities_founder_actor_id_foreign FOREIGN KEY (founder_actor_id) REFERENCES public.actors(id) ON DELETE SET NULL;


--
-- Name: institutional_entities institutional_entities_idea_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.institutional_entities
    ADD CONSTRAINT institutional_entities_idea_id_foreign FOREIGN KEY (idea_id) REFERENCES public.ideas(id) ON DELETE SET NULL;


--
-- Name: institutional_entities institutional_entities_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.institutional_entities
    ADD CONSTRAINT institutional_entities_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: legacy_vaults legacy_vaults_world_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.legacy_vaults
    ADD CONSTRAINT legacy_vaults_world_id_foreign FOREIGN KEY (world_id) REFERENCES public.worlds(id) ON DELETE CASCADE;


--
-- Name: legendary_agents legendary_agents_alignment_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.legendary_agents
    ADD CONSTRAINT legendary_agents_alignment_id_foreign FOREIGN KEY (alignment_id) REFERENCES public.demiurges(id) ON DELETE SET NULL;


--
-- Name: legendary_agents legendary_agents_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.legendary_agents
    ADD CONSTRAINT legendary_agents_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: legends legends_legendary_agent_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.legends
    ADD CONSTRAINT legends_legendary_agent_id_foreign FOREIGN KEY (legendary_agent_id) REFERENCES public.legendary_agents(id) ON DELETE SET NULL;


--
-- Name: material_instances material_instances_material_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.material_instances
    ADD CONSTRAINT material_instances_material_id_foreign FOREIGN KEY (material_id) REFERENCES public.materials(id) ON DELETE CASCADE;


--
-- Name: material_instances material_instances_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.material_instances
    ADD CONSTRAINT material_instances_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: material_logs material_logs_material_instance_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.material_logs
    ADD CONSTRAINT material_logs_material_instance_id_foreign FOREIGN KEY (material_instance_id) REFERENCES public.material_instances(id) ON DELETE CASCADE;


--
-- Name: material_mutations material_mutations_child_material_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.material_mutations
    ADD CONSTRAINT material_mutations_child_material_id_foreign FOREIGN KEY (child_material_id) REFERENCES public.materials(id) ON DELETE CASCADE;


--
-- Name: material_mutations material_mutations_parent_material_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.material_mutations
    ADD CONSTRAINT material_mutations_parent_material_id_foreign FOREIGN KEY (parent_material_id) REFERENCES public.materials(id) ON DELETE CASCADE;


--
-- Name: material_pressures material_pressures_material_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.material_pressures
    ADD CONSTRAINT material_pressures_material_id_foreign FOREIGN KEY (material_id) REFERENCES public.materials(id) ON DELETE CASCADE;


--
-- Name: myth_scars myth_scars_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.myth_scars
    ADD CONSTRAINT myth_scars_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: myths myths_chronicle_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.myths
    ADD CONSTRAINT myths_chronicle_id_foreign FOREIGN KEY (chronicle_id) REFERENCES public.chronicles(id) ON DELETE SET NULL;


--
-- Name: myths myths_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.myths
    ADD CONSTRAINT myths_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: narrative_edges narrative_edges_from_node_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.narrative_edges
    ADD CONSTRAINT narrative_edges_from_node_id_foreign FOREIGN KEY (from_node_id) REFERENCES public.narrative_nodes(id) ON DELETE CASCADE;


--
-- Name: narrative_edges narrative_edges_to_node_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.narrative_edges
    ADD CONSTRAINT narrative_edges_to_node_id_foreign FOREIGN KEY (to_node_id) REFERENCES public.narrative_nodes(id) ON DELETE CASCADE;


--
-- Name: narrative_feedback_signals narrative_feedback_signals_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.narrative_feedback_signals
    ADD CONSTRAINT narrative_feedback_signals_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: narrative_jobs narrative_jobs_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.narrative_jobs
    ADD CONSTRAINT narrative_jobs_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: narrative_nodes narrative_nodes_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.narrative_nodes
    ADD CONSTRAINT narrative_nodes_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: narrative_series narrative_series_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.narrative_series
    ADD CONSTRAINT narrative_series_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: narrative_states narrative_states_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.narrative_states
    ADD CONSTRAINT narrative_states_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: narratives narratives_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.narratives
    ADD CONSTRAINT narratives_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: religions religions_origin_myth_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.religions
    ADD CONSTRAINT religions_origin_myth_id_foreign FOREIGN KEY (origin_myth_id) REFERENCES public.myths(id) ON DELETE SET NULL;


--
-- Name: religions religions_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.religions
    ADD CONSTRAINT religions_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: schools schools_founder_actor_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.schools
    ADD CONSTRAINT schools_founder_actor_id_foreign FOREIGN KEY (founder_actor_id) REFERENCES public.actors(id) ON DELETE SET NULL;


--
-- Name: schools schools_idea_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.schools
    ADD CONSTRAINT schools_idea_id_foreign FOREIGN KEY (idea_id) REFERENCES public.ideas(id) ON DELETE CASCADE;


--
-- Name: schools schools_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.schools
    ADD CONSTRAINT schools_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: serial_chapters serial_chapters_chronicle_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.serial_chapters
    ADD CONSTRAINT serial_chapters_chronicle_id_foreign FOREIGN KEY (chronicle_id) REFERENCES public.chronicles(id) ON DELETE SET NULL;


--
-- Name: serial_chapters serial_chapters_series_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.serial_chapters
    ADD CONSTRAINT serial_chapters_series_id_foreign FOREIGN KEY (series_id) REFERENCES public.narrative_series(id) ON DELETE CASCADE;


--
-- Name: simulation_tick_manifests simulation_tick_manifests_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.simulation_tick_manifests
    ADD CONSTRAINT simulation_tick_manifests_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: skills skills_vocation_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.skills
    ADD CONSTRAINT skills_vocation_id_foreign FOREIGN KEY (vocation_id) REFERENCES public.vocation_definitions(id) ON DELETE CASCADE;


--
-- Name: social_contracts social_contracts_institutional_entity_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.social_contracts
    ADD CONSTRAINT social_contracts_institutional_entity_id_foreign FOREIGN KEY (institutional_entity_id) REFERENCES public.institutional_entities(id) ON DELETE SET NULL;


--
-- Name: social_contracts social_contracts_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.social_contracts
    ADD CONSTRAINT social_contracts_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: story_bibles story_bibles_series_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.story_bibles
    ADD CONSTRAINT story_bibles_series_id_foreign FOREIGN KEY (series_id) REFERENCES public.narrative_series(id) ON DELETE CASCADE;


--
-- Name: supreme_entities supreme_entities_actor_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.supreme_entities
    ADD CONSTRAINT supreme_entities_actor_id_foreign FOREIGN KEY (actor_id) REFERENCES public.actors(id) ON DELETE SET NULL;


--
-- Name: supreme_entities supreme_entities_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.supreme_entities
    ADD CONSTRAINT supreme_entities_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: universe_achievements universe_achievements_achievement_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universe_achievements
    ADD CONSTRAINT universe_achievements_achievement_id_foreign FOREIGN KEY (achievement_id) REFERENCES public.achievements(id) ON DELETE CASCADE;


--
-- Name: universe_achievements universe_achievements_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universe_achievements
    ADD CONSTRAINT universe_achievements_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: universe_bridges universe_bridges_source_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universe_bridges
    ADD CONSTRAINT universe_bridges_source_universe_id_foreign FOREIGN KEY (source_universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: universe_bridges universe_bridges_target_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universe_bridges
    ADD CONSTRAINT universe_bridges_target_universe_id_foreign FOREIGN KEY (target_universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: universe_decision_models universe_decision_models_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universe_decision_models
    ADD CONSTRAINT universe_decision_models_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: universe_histories universe_histories_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universe_histories
    ADD CONSTRAINT universe_histories_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: universe_interactions universe_interactions_universe_a_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universe_interactions
    ADD CONSTRAINT universe_interactions_universe_a_id_foreign FOREIGN KEY (universe_a_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: universe_interactions universe_interactions_universe_b_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universe_interactions
    ADD CONSTRAINT universe_interactions_universe_b_id_foreign FOREIGN KEY (universe_b_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: universe_snapshots universe_snapshots_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universe_snapshots
    ADD CONSTRAINT universe_snapshots_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: universes universes_multiverse_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universes
    ADD CONSTRAINT universes_multiverse_id_foreign FOREIGN KEY (multiverse_id) REFERENCES public.multiverses(id) ON DELETE SET NULL;


--
-- Name: universes universes_parent_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universes
    ADD CONSTRAINT universes_parent_universe_id_foreign FOREIGN KEY (parent_universe_id) REFERENCES public.universes(id) ON DELETE SET NULL;


--
-- Name: universes universes_world_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.universes
    ADD CONSTRAINT universes_world_id_foreign FOREIGN KEY (world_id) REFERENCES public.worlds(id) ON DELETE CASCADE;


--
-- Name: user_claims user_claims_achievement_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.user_claims
    ADD CONSTRAINT user_claims_achievement_id_foreign FOREIGN KEY (achievement_id) REFERENCES public.achievements(id) ON DELETE CASCADE;


--
-- Name: user_claims user_claims_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.user_claims
    ADD CONSTRAINT user_claims_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE SET NULL;


--
-- Name: user_claims user_claims_user_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.user_claims
    ADD CONSTRAINT user_claims_user_id_foreign FOREIGN KEY (user_id) REFERENCES public.users(id) ON DELETE CASCADE;


--
-- Name: visual_branches visual_branches_legendary_agent_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.visual_branches
    ADD CONSTRAINT visual_branches_legendary_agent_id_foreign FOREIGN KEY (legendary_agent_id) REFERENCES public.legendary_agents(id) ON DELETE CASCADE;


--
-- Name: visual_mutations visual_mutations_visual_branch_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.visual_mutations
    ADD CONSTRAINT visual_mutations_visual_branch_id_foreign FOREIGN KEY (visual_branch_id) REFERENCES public.visual_branches(id) ON DELETE CASCADE;


--
-- Name: world_events world_events_parent_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.world_events
    ADD CONSTRAINT world_events_parent_id_foreign FOREIGN KEY (parent_id) REFERENCES public.chronicles(id) ON DELETE SET NULL;


--
-- Name: world_events world_events_universe_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.world_events
    ADD CONSTRAINT world_events_universe_id_foreign FOREIGN KEY (universe_id) REFERENCES public.universes(id) ON DELETE CASCADE;


--
-- Name: world_ruleset_runtime world_ruleset_runtime_world_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.world_ruleset_runtime
    ADD CONSTRAINT world_ruleset_runtime_world_id_foreign FOREIGN KEY (world_id) REFERENCES public.worlds(id) ON DELETE CASCADE;


--
-- Name: worlds worlds_multiverse_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.worlds
    ADD CONSTRAINT worlds_multiverse_id_foreign FOREIGN KEY (multiverse_id) REFERENCES public.multiverses(id) ON DELETE SET NULL;


--
-- Name: worlds worlds_primary_ruleset_id_foreign; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.worlds
    ADD CONSTRAINT worlds_primary_ruleset_id_foreign FOREIGN KEY (primary_ruleset_id) REFERENCES public.ruleset_definitions(id);


--
-- PostgreSQL database dump complete
--


