-- Drop old constraint
ALTER TABLE products DROP CONSTRAINT IF EXISTS products_tax_rate_check;

-- Add new constraint allowing any percentage between 0 and 100
ALTER TABLE products ADD CONSTRAINT products_tax_rate_check CHECK (tax_rate >= 0 AND tax_rate <= 100);
