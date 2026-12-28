CREATE TABLE role_grants (
    identity_id UUID NOT NULL REFERENCES identities (id) ON DELETE CASCADE,
    role TEXT NOT NULL,
    community_id UUID REFERENCES communities (id),
    granted_by UUID,
    created_at TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp(),
    CONSTRAINT role_grants_key UNIQUE NULLS NOT DISTINCT (identity_id, role, community_id),
    CONSTRAINT role_grants_role_check CHECK (
        role IN ('platform_admin', 'platform_moderator', 'community_admin', 'community_moderator')
    ),
    CONSTRAINT role_grants_scope_check CHECK (
        CASE
            WHEN role IN ('platform_admin', 'platform_moderator') THEN community_id IS NULL
            ELSE community_id IS NOT NULL
        END
    )
);

CREATE INDEX role_grants_holders_idx
    ON role_grants (role, community_id, created_at DESC, identity_id DESC);

DO $$
DECLARE
    legacy_permissions CONSTANT TEXT[] := ARRAY[
        'accounts.admit', 'accounts.restrict', 'articles.edit_protected',
        'articles.protect', 'audit_log.read', 'bots.manage', 'content.redact',
        'discussions.moderate', 'instance.configure', 'invitations.manage',
        'media.remove', 'reports.manage', 'roles.assign', 'roles.manage', 'system.view'
    ];
    unmigrated TEXT;
BEGIN
    WITH numbered_roles AS (
        SELECT roles.id, row_number() OVER (ORDER BY roles.created_at, roles.id) AS role_no
        FROM roles
    ),
    holders AS (
        SELECT role_assignments.identity_id,
               array_agg(DISTINCT numbered_roles.role_no ORDER BY numbered_roles.role_no)
                   AS role_numbers,
               COALESCE(
                   array_agg(DISTINCT role_permissions.permission ORDER BY role_permissions.permission)
                       FILTER (WHERE role_permissions.permission IS NOT NULL),
                   '{}'
               ) AS permissions
        FROM role_assignments
        JOIN numbered_roles ON numbered_roles.id = role_assignments.role_id
        LEFT JOIN role_permissions ON role_permissions.role_id = role_assignments.role_id
        GROUP BY role_assignments.identity_id
    ),
    rejected AS (
        SELECT holders.role_numbers, holders.permissions,
               (users.id IS NOT NULL AND users.verification_deadline IS NULL) AS verified_user
        FROM holders
        LEFT JOIN users ON users.id = holders.identity_id
        WHERE cardinality(holders.permissions) > 0
          AND (users.id IS NULL
               OR users.verification_deadline IS NOT NULL
               OR NOT (holders.permissions @> legacy_permissions
                       AND holders.permissions <@ legacy_permissions))
    )
    SELECT string_agg(
               format(
                   'roles %s with permissions %s (verified user: %s, holders: %s)',
                   role_numbers,
                   permissions,
                   CASE WHEN verified_user THEN 'yes' ELSE 'no' END,
                   holder_count
               ),
               '; '
           )
    INTO unmigrated
    FROM (
        SELECT role_numbers, permissions, verified_user, count(*) AS holder_count
        FROM rejected
        GROUP BY role_numbers, permissions, verified_user
    ) AS groups;

    IF unmigrated IS NOT NULL THEN
        RAISE EXCEPTION 'role assignments cannot be migrated to system roles: %', unmigrated
            USING ERRCODE = 'check_violation',
                  HINT = 'Before upgrading, give these accounts every permission or none, and remove roles with permissions from bots and unverified accounts.';
    END IF;

    INSERT INTO role_grants (identity_id, role, granted_by, created_at)
    SELECT role_assignments.identity_id, 'platform_admin', NULL, min(role_assignments.created_at)
    FROM role_assignments
    JOIN role_permissions ON role_permissions.role_id = role_assignments.role_id
    GROUP BY role_assignments.identity_id
    HAVING array_agg(DISTINCT role_permissions.permission) @> legacy_permissions;
END;
$$;

CREATE FUNCTION reject_legacy_role_changes() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION 'legacy role tables are frozen; roles are system roles now'
        USING ERRCODE = 'insufficient_privilege';
END;
$$;

CREATE TRIGGER roles_frozen
    BEFORE INSERT OR UPDATE OR DELETE ON roles
    FOR EACH ROW EXECUTE FUNCTION reject_legacy_role_changes();

CREATE TRIGGER roles_not_truncated
    BEFORE TRUNCATE ON roles
    FOR EACH STATEMENT EXECUTE FUNCTION reject_legacy_role_changes();

CREATE TRIGGER role_permissions_frozen
    BEFORE INSERT OR UPDATE OR DELETE ON role_permissions
    FOR EACH ROW EXECUTE FUNCTION reject_legacy_role_changes();

CREATE TRIGGER role_permissions_not_truncated
    BEFORE TRUNCATE ON role_permissions
    FOR EACH STATEMENT EXECUTE FUNCTION reject_legacy_role_changes();

CREATE FUNCTION reject_legacy_role_assignment_changes() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'DELETE'
       AND NOT EXISTS (SELECT 1 FROM identities WHERE identities.id = OLD.identity_id) THEN
        RETURN OLD;
    END IF;
    RAISE EXCEPTION 'legacy role tables are frozen; roles are system roles now'
        USING ERRCODE = 'insufficient_privilege';
END;
$$;

CREATE TRIGGER role_assignments_frozen
    BEFORE INSERT OR UPDATE OR DELETE ON role_assignments
    FOR EACH ROW EXECUTE FUNCTION reject_legacy_role_assignment_changes();

CREATE TRIGGER role_assignments_not_truncated
    BEFORE TRUNCATE ON role_assignments
    FOR EACH STATEMENT EXECUTE FUNCTION reject_legacy_role_changes();
