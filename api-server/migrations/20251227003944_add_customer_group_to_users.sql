-- Add customer_group_id to users table
ALTER TABLE users
ADD COLUMN customer_group_id BIGINT REFERENCES customer_groups(id) ON DELETE SET NULL;

-- Create index for better query performance
CREATE INDEX idx_users_customer_group_id ON users(customer_group_id);

-- Add comment
COMMENT ON COLUMN users.customer_group_id IS 'Reference to customer_groups table - associates user with a customer group';
