ALTER TABLE admin_policy ADD COLUMN report_categories text[] NOT NULL DEFAULT
    ARRAY['phishing','impersonation','misleading','abuse','copyright','privacy','suspicious_activity','other']::text[]
    CHECK (cardinality(report_categories)>0 AND report_categories <@
    ARRAY['phishing','impersonation','misleading','abuse','copyright','privacy','suspicious_activity','other']::text[]);
