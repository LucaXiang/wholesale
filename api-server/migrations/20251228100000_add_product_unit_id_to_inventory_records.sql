ALTER TABLE inventory_records ADD COLUMN product_unit_id BIGINT REFERENCES product_units(id) ON DELETE SET NULL;
