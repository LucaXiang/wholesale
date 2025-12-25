-- Create inventory_records table
CREATE TABLE inventory_records (
    id BIGSERIAL PRIMARY KEY,
    product_id BIGINT NOT NULL REFERENCES products(id),
    record_type VARCHAR(10) NOT NULL CHECK (record_type IN ('IN', 'OUT')),
    quantity INTEGER NOT NULL CHECK (quantity > 0),
    unit_price DECIMAL(10, 2) NOT NULL,
    total_price DECIMAL(12, 2) NOT NULL,
    note TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Indexes for common queries
CREATE INDEX idx_inventory_records_product_id ON inventory_records(product_id);
CREATE INDEX idx_inventory_records_record_type ON inventory_records(record_type);
CREATE INDEX idx_inventory_records_created_at ON inventory_records(created_at DESC);

-- Trigger to auto-update updated_at
CREATE TRIGGER update_inventory_records_updated_at
    BEFORE UPDATE ON inventory_records
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();
