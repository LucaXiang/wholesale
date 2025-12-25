-- Seed default admin user
-- Username: admin
-- Password: admin123
-- Note: Password hash generated with bcrypt cost 12

INSERT INTO users (username, password_hash, permissions)
VALUES (
    'admin',
    '$2b$12$UEYjQNLfInSTKWfpPHNVbeHe620JLydNVMMJ37u5qRDnlbfKCOGjS',
    '["*"]'::jsonb
)
ON CONFLICT (username) DO NOTHING;
