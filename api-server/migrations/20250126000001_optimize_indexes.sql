-- Index Optimization Migration
-- Adds composite indexes and search optimization for better query performance

-- 1. Composite indexes for common filter + sort patterns
-- Products: is_active filter + created_at sorting (used in list queries)
CREATE INDEX IF NOT EXISTS idx_products_active_created
    ON products(is_active, created_at DESC);

-- Suppliers: is_active filter + created_at sorting
CREATE INDEX IF NOT EXISTS idx_suppliers_active_created
    ON suppliers(is_active, created_at DESC);

-- Customers: is_active filter + created_at sorting
CREATE INDEX IF NOT EXISTS idx_customers_active_created
    ON customers(is_active, created_at DESC);

-- Categories: is_active filter + created_at sorting
CREATE INDEX IF NOT EXISTS idx_categories_active_created
    ON categories(is_active, created_at DESC);

-- 2. Inventory records composite index
-- Query pattern: filter by product_id + record_type, sort by created_at
CREATE INDEX IF NOT EXISTS idx_inventory_product_type_date
    ON inventory_records(product_id, record_type, created_at DESC);

-- 3. Products category composite index
-- Query pattern: filter by category_id + sub_category
CREATE INDEX IF NOT EXISTS idx_products_category_sub
    ON products(category_id, sub_category)
    WHERE sub_category IS NOT NULL;

-- 4. Enable pg_trgm extension for fuzzy text search (if not already enabled)
CREATE EXTENSION IF NOT EXISTS pg_trgm;

-- 5. GIN indexes for case-insensitive text search optimization
-- Products name search (supports ILIKE queries)
CREATE INDEX IF NOT EXISTS idx_products_name_trgm
    ON products USING gin(name gin_trgm_ops);

-- Products description search
CREATE INDEX IF NOT EXISTS idx_products_description_trgm
    ON products USING gin(description gin_trgm_ops);

-- Suppliers name search
CREATE INDEX IF NOT EXISTS idx_suppliers_name_trgm
    ON suppliers USING gin(name gin_trgm_ops);

-- Customers name search
CREATE INDEX IF NOT EXISTS idx_customers_name_trgm
    ON customers USING gin(name gin_trgm_ops);

-- 6. Covering index for products list query (includes commonly accessed columns)
-- This avoids index-only scans needing to access the heap
CREATE INDEX IF NOT EXISTS idx_products_list_covering
    ON products(is_active, created_at DESC)
    INCLUDE (id, name, sku, price, stock_quantity, supplier_id, category_id);

-- 7. Foreign key indexes for JOIN optimization (some already exist, adding missing ones)
-- These are crucial for JOIN performance in find_with_filter_and_relations
-- Already exist: idx_products_supplier_id, idx_products_category_id
-- Just ensuring they're optimal for JOIN queries

-- Add comment documenting index strategy
COMMENT ON INDEX idx_products_active_created IS
    'Composite index for list queries with is_active filter and created_at sorting';

COMMENT ON INDEX idx_products_list_covering IS
    'Covering index for products list - includes commonly accessed columns to avoid heap access';

COMMENT ON INDEX idx_products_name_trgm IS
    'Trigram GIN index for case-insensitive fuzzy search on product names (ILIKE optimization)';

COMMENT ON INDEX idx_inventory_product_type_date IS
    'Composite index for inventory queries filtered by product and type, sorted by date';
