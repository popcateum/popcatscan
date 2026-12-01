-- Unapproved configuration changes belong to the grant under which they were proposed.
CREATE FUNCTION withdraw_mcp_setting_proposals() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.version <> OLD.version THEN
        UPDATE admin_setting_proposals
           SET status='withdrawn', decided_at=now(), decided_by='system',
               decision_reason='The originating AI connection changed.'
         WHERE actor='ai:' || NEW.id::text AND status='pending';
    END IF;
    RETURN NEW;
END
$$;
CREATE TRIGGER withdraw_mcp_setting_proposals
AFTER UPDATE OF version ON mcp_connections FOR EACH ROW
EXECUTE FUNCTION withdraw_mcp_setting_proposals();
