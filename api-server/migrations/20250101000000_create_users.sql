-- Create users table for authentication and RBAC
CREATE TABLE users (
    id BIGSERIAL PRIMARY KEY,
    username VARCHAR(50) NOT NULL UNIQUE,
    password_hash VARCHAR(255) NOT NULL,
    permissions JSONB NOT NULL DEFAULT '[]'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Indexes
CREATE INDEX idx_users_username ON users(username);
CREATE INDEX idx_users_permissions ON users USING gin(permissions);

-- Comments
COMMENT ON TABLE users IS 'System users for authentication';
COMMENT ON COLUMN users.permissions IS 'JSONB array of permission strings, defined by application layer';
