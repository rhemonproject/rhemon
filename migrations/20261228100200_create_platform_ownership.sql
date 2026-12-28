CREATE TABLE platform_ownership (
    singleton BOOLEAN PRIMARY KEY DEFAULT true,
    identity_id UUID NOT NULL REFERENCES users (id),
    since TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp(),
    CONSTRAINT platform_ownership_singleton_check CHECK (singleton)
);

CREATE TABLE platform_ownership_changes (
    id UUID PRIMARY KEY,
    previous_owner_id UUID,
    owner_id UUID NOT NULL,
    previous_owner_role TEXT,
    source TEXT NOT NULL,
    changed_at TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp(),
    CONSTRAINT platform_ownership_changes_source_check CHECK (source IN ('command_line')),
    CONSTRAINT platform_ownership_changes_previous_role_check CHECK (
        CASE
            WHEN previous_owner_id IS NULL THEN previous_owner_role IS NULL
            ELSE previous_owner_role IN ('platform_admin', 'member')
        END
    ),
    CONSTRAINT platform_ownership_changes_distinct_check
        CHECK (previous_owner_id IS DISTINCT FROM owner_id)
);

CREATE FUNCTION reject_platform_ownership_removal() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION 'the platform owner can only be replaced'
        USING ERRCODE = 'restrict_violation';
END;
$$;

CREATE TRIGGER platform_ownership_not_deleted
    BEFORE DELETE ON platform_ownership
    FOR EACH ROW EXECUTE FUNCTION reject_platform_ownership_removal();

CREATE TRIGGER platform_ownership_not_truncated
    BEFORE TRUNCATE ON platform_ownership
    FOR EACH STATEMENT EXECUTE FUNCTION reject_platform_ownership_removal();

CREATE FUNCTION require_eligible_platform_owner() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM users
        WHERE users.id = NEW.identity_id AND users.verification_deadline IS NULL
    ) THEN
        RAISE EXCEPTION 'the platform owner must be a verified account'
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM account_restrictions
        WHERE account_restrictions.identity_id = NEW.identity_id
          AND account_restrictions.ended_at IS NULL
          AND (account_restrictions.expires_at IS NULL
               OR account_restrictions.expires_at > now())
    ) THEN
        RAISE EXCEPTION 'the platform owner must not be restricted'
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER platform_ownership_eligible
    BEFORE INSERT OR UPDATE ON platform_ownership
    FOR EACH ROW EXECUTE FUNCTION require_eligible_platform_owner();

CREATE FUNCTION reject_platform_ownership_history_changes() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION 'platform ownership changes are immutable'
        USING ERRCODE = 'insufficient_privilege';
END;
$$;

CREATE TRIGGER platform_ownership_changes_immutable
    BEFORE UPDATE OR DELETE ON platform_ownership_changes
    FOR EACH ROW EXECUTE FUNCTION reject_platform_ownership_history_changes();

CREATE TRIGGER platform_ownership_changes_not_truncated
    BEFORE TRUNCATE ON platform_ownership_changes
    FOR EACH STATEMENT EXECUTE FUNCTION reject_platform_ownership_history_changes();

CREATE FUNCTION keep_platform_owner_verified() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.verification_deadline IS NOT NULL
        AND EXISTS (SELECT 1 FROM platform_ownership WHERE identity_id = NEW.id)
    THEN
        RAISE EXCEPTION 'the platform owner must stay verified'
            USING ERRCODE = 'restrict_violation';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER users_platform_owner_verified
    BEFORE UPDATE OF verification_deadline ON users
    FOR EACH ROW EXECUTE FUNCTION keep_platform_owner_verified();

CREATE FUNCTION reject_platform_owner_restriction() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF EXISTS (SELECT 1 FROM platform_ownership WHERE identity_id = NEW.identity_id) THEN
        RAISE EXCEPTION 'the platform owner cannot be restricted'
            USING ERRCODE = 'restrict_violation';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER account_restrictions_platform_owner
    BEFORE INSERT ON account_restrictions
    FOR EACH ROW EXECUTE FUNCTION reject_platform_owner_restriction();

CREATE FUNCTION keep_platform_owner_admission() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF (TG_OP = 'DELETE' OR NEW.identity_id IS DISTINCT FROM OLD.identity_id)
        AND EXISTS (SELECT 1 FROM platform_ownership WHERE identity_id = OLD.identity_id)
    THEN
        RAISE EXCEPTION 'the admission of the platform owner cannot be withdrawn'
            USING ERRCODE = 'restrict_violation';
    END IF;
    IF TG_OP = 'DELETE' THEN
        RETURN OLD;
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER instance_admissions_platform_owner
    BEFORE UPDATE OR DELETE ON instance_admissions
    FOR EACH ROW EXECUTE FUNCTION keep_platform_owner_admission();

ALTER TABLE account_restrictions
    ADD COLUMN ended_source TEXT,
    ADD CONSTRAINT account_restrictions_ended_source_check
        CHECK (ended_source IN ('command_line')),
    DROP CONSTRAINT account_restrictions_end_check,
    ADD CONSTRAINT account_restrictions_end_check CHECK (
        CASE
            WHEN ended_at IS NULL
                THEN ended_by IS NULL AND end_note IS NULL AND ended_source IS NULL
            WHEN ended_source IS NOT NULL THEN ended_by IS NULL
            WHEN ended_by IS NULL
                THEN end_note IS NULL AND ended_at IS NOT DISTINCT FROM expires_at
            ELSE true
        END
    );

CREATE OR REPLACE FUNCTION protect_account_restriction_history() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'UPDATE' THEN
        IF OLD.ended_at IS NULL
            AND NEW.ended_at IS NOT NULL
            AND to_jsonb(NEW) - ARRAY['ended_at', 'ended_by', 'end_note', 'ended_source']
                = to_jsonb(OLD) - ARRAY['ended_at', 'ended_by', 'end_note', 'ended_source']
        THEN
            RETURN NEW;
        END IF;
    END IF;
    RAISE EXCEPTION 'account restrictions can only be ended once'
        USING ERRCODE = 'restrict_violation';
END;
$$;
