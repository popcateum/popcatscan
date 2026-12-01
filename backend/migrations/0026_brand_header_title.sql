ALTER TABLE admin_brand_versions
    ADD COLUMN header_title text CHECK (char_length(header_title) BETWEEN 1 AND 64);
