-- Add custom_id and barcode columns to products table
ALTER TABLE products ADD COLUMN custom_id VARCHAR(50);
ALTER TABLE products ADD COLUMN barcode VARCHAR(100);

-- Add indexes for faster search
CREATE INDEX idx_products_custom_id ON products(custom_id);
CREATE INDEX idx_products_barcode ON products(barcode);
