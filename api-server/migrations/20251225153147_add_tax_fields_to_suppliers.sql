-- Add tax fields to suppliers table
ALTER TABLE suppliers
    ADD COLUMN nif VARCHAR(50),
    ADD COLUMN postal_code VARCHAR(20),
    ADD COLUMN city VARCHAR(100),
    ADD COLUMN province VARCHAR(100),
    ADD COLUMN country VARCHAR(100);

-- Add index for NIF
CREATE INDEX idx_suppliers_nif ON suppliers(nif);
