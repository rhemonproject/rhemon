CREATE TABLE communities (
    id UUID PRIMARY KEY,
    key TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT communities_key_key UNIQUE (key),
    CONSTRAINT communities_key_format_check CHECK (key ~ '^[a-z][a-z0-9_]{0,63}$')
);

INSERT INTO communities (id, key) VALUES ('636f6d6d-0000-4000-8000-000000000001', 'rhemon');

CREATE FUNCTION protect_central_community() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'TRUNCATE' THEN
        RAISE EXCEPTION 'communities cannot be truncated'
            USING ERRCODE = 'restrict_violation';
    END IF;
    IF OLD.id = '636f6d6d-0000-4000-8000-000000000001' THEN
        RAISE EXCEPTION 'the central community cannot be changed or removed'
            USING ERRCODE = 'restrict_violation';
    END IF;
    IF TG_OP = 'DELETE' THEN
        RETURN OLD;
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER communities_central_protected
    BEFORE UPDATE OR DELETE ON communities
    FOR EACH ROW EXECUTE FUNCTION protect_central_community();

CREATE TRIGGER communities_not_truncated
    BEFORE TRUNCATE ON communities
    FOR EACH STATEMENT EXECUTE FUNCTION protect_central_community();

ALTER TABLE articles
    ADD COLUMN community_id UUID NOT NULL DEFAULT '636f6d6d-0000-4000-8000-000000000001';

ALTER TABLE articles
    ADD CONSTRAINT articles_community_id_fkey
    FOREIGN KEY (community_id) REFERENCES communities (id) NOT VALID;
