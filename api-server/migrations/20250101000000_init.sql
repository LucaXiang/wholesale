-- Initial Migration
-- Combined from previous migrations to establish a clean baseline

-- 0. Extensions
CREATE EXTENSION IF NOT EXISTS pg_trgm;

-- 1. Common Functions
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ language 'plpgsql';

-- 2. Enums
CREATE TYPE target_type_enum AS ENUM ('GROUP', 'CUSTOMER');
CREATE TYPE scope_enum AS ENUM ('GLOBAL', 'CATEGORY', 'TAG', 'PRODUCT');
CREATE TYPE modifier_type_enum AS ENUM ('PERCENTAGE', 'FIXED_AMOUNT');

-- 3. Tables

-- Users Table
CREATE TABLE users (
    id BIGSERIAL PRIMARY KEY,
    username VARCHAR(50) NOT NULL UNIQUE,
    password_hash VARCHAR(255) NOT NULL,
    permissions JSONB NOT NULL DEFAULT '[]',
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_users_username ON users(username);
CREATE INDEX idx_users_permissions ON users USING gin(permissions);

CREATE TRIGGER update_users_updated_at
    BEFORE UPDATE ON users
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

-- Suppliers Table
CREATE TABLE suppliers (
    id BIGSERIAL PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    contact_person VARCHAR(255),
    phone VARCHAR(50),
    email VARCHAR(255),
    address TEXT,
    nif VARCHAR(50),
    postal_code VARCHAR(20),
    city VARCHAR(100),
    province VARCHAR(100),
    country VARCHAR(100),
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_suppliers_name ON suppliers(name);
CREATE INDEX idx_suppliers_is_active ON suppliers(is_active);
CREATE INDEX idx_suppliers_nif ON suppliers(nif);
CREATE INDEX idx_suppliers_name_trgm ON suppliers USING gin(name gin_trgm_ops);
CREATE INDEX idx_suppliers_active_created ON suppliers(is_active, created_at DESC);

CREATE TRIGGER update_suppliers_updated_at
    BEFORE UPDATE ON suppliers
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

-- Customer Groups Table
CREATE TABLE customer_groups (
    id BIGSERIAL PRIMARY KEY,
    name VARCHAR(100) NOT NULL,
    description TEXT,
    parent_group_id BIGINT REFERENCES customer_groups(id) ON DELETE SET NULL,
    color VARCHAR(50),
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE UNIQUE INDEX uq_customer_groups_name ON customer_groups(name);
CREATE INDEX idx_customer_groups_parent_id ON customer_groups(parent_group_id);
CREATE INDEX idx_customer_groups_is_active ON customer_groups(is_active);

CREATE TRIGGER update_customer_groups_updated_at
    BEFORE UPDATE ON customer_groups
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

-- Customers Table
CREATE TABLE customers (
    id BIGSERIAL PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    contact_person VARCHAR(255),
    phone VARCHAR(50),
    email VARCHAR(255),
    address TEXT,
    nif VARCHAR(50),
    postal_code VARCHAR(20),
    city VARCHAR(100),
    province VARCHAR(100),
    country VARCHAR(100),
    customer_group_id BIGINT REFERENCES customer_groups(id) ON DELETE SET NULL,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_customers_name ON customers(name);
CREATE INDEX idx_customers_nif ON customers(nif);
CREATE INDEX idx_customers_is_active ON customers(is_active);
CREATE INDEX idx_customers_group_id ON customers(customer_group_id);
CREATE INDEX idx_customers_name_trgm ON customers USING gin(name gin_trgm_ops);
CREATE INDEX idx_customers_active_created ON customers(is_active, created_at DESC);

CREATE TRIGGER update_customers_updated_at
    BEFORE UPDATE ON customers
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

-- Categories Table
CREATE TABLE categories (
    id BIGSERIAL PRIMARY KEY,
    name VARCHAR(100) NOT NULL,
    description TEXT,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE UNIQUE INDEX uq_categories_name ON categories(name);
CREATE INDEX idx_categories_active_created ON categories(is_active, created_at DESC);

CREATE TRIGGER update_categories_modtime
    BEFORE UPDATE ON categories
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

-- Products Table
CREATE TABLE products (
    id BIGSERIAL PRIMARY KEY,
    supplier_id BIGINT NOT NULL REFERENCES suppliers(id),
    category_id BIGINT NOT NULL REFERENCES categories(id),
    name VARCHAR(255) NOT NULL,
    name_es VARCHAR(255),
    sku VARCHAR(50) NOT NULL UNIQUE,
    product_id BIGINT NOT NULL UNIQUE,
    barcode VARCHAR(100) UNIQUE,
    description TEXT,
    tax_rate INTEGER NOT NULL CHECK (tax_rate >= 0 AND tax_rate <= 100),
    price DECIMAL(10, 2) NOT NULL,
    cost_price DECIMAL(10, 2) NOT NULL DEFAULT 0,
    stock_quantity INTEGER NOT NULL DEFAULT 0,
    sub_category VARCHAR(100),
    base_unit VARCHAR(20) NOT NULL DEFAULT '个',
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_products_supplier_id ON products(supplier_id);
CREATE INDEX idx_products_category_id ON products(category_id);
CREATE INDEX idx_products_sku ON products(sku);
CREATE INDEX idx_products_is_active ON products(is_active);
CREATE INDEX idx_products_product_id ON products(product_id);
CREATE INDEX idx_products_barcode ON products(barcode);
CREATE INDEX idx_products_cost_price ON products(cost_price);
CREATE INDEX idx_products_active_created ON products(is_active, created_at DESC);
CREATE INDEX idx_products_category_sub ON products(category_id, sub_category) WHERE sub_category IS NOT NULL;
CREATE INDEX idx_products_name_trgm ON products USING gin(name gin_trgm_ops);
CREATE INDEX idx_products_description_trgm ON products USING gin(description gin_trgm_ops);
CREATE INDEX idx_products_list_covering ON products(is_active, created_at DESC) INCLUDE (id, name, sku, price, stock_quantity, supplier_id, category_id);

CREATE TRIGGER update_products_updated_at
    BEFORE UPDATE ON products
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

-- Product Units Table
CREATE TABLE product_units (
    id BIGSERIAL PRIMARY KEY,
    product_id BIGINT NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    unit_name VARCHAR(20) NOT NULL,
    barcode VARCHAR(100),
    conversion_factor DECIMAL(12, 4) NOT NULL CHECK (conversion_factor > 0),
    level INT NOT NULL DEFAULT 0,
    description VARCHAR(100),
    price_multiplier DECIMAL(10, 4) DEFAULT 1.0 CHECK (price_multiplier > 0),
    is_purchasable BOOLEAN DEFAULT true,
    is_salable BOOLEAN DEFAULT true,
    is_default BOOLEAN DEFAULT false,
    is_active BOOLEAN DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(product_id, unit_name),
    UNIQUE(barcode)
);

CREATE INDEX idx_product_units_product_id ON product_units(product_id);
CREATE INDEX idx_product_units_level ON product_units(level);
CREATE INDEX idx_product_units_barcode ON product_units(barcode) WHERE barcode IS NOT NULL;
CREATE INDEX idx_product_units_is_default ON product_units(is_default);
CREATE INDEX idx_product_units_is_active ON product_units(is_active);

CREATE TRIGGER update_product_units_updated_at
    BEFORE UPDATE ON product_units
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

-- Tags Table
CREATE TABLE tags (
    id BIGSERIAL PRIMARY KEY,
    name VARCHAR(50) NOT NULL UNIQUE,
    color VARCHAR(7) NOT NULL CHECK (color ~ '^#[0-9A-Fa-f]{6}$'),
    is_system BOOLEAN NOT NULL DEFAULT false,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_tags_name ON tags(name);
CREATE INDEX idx_tags_is_active ON tags(is_active);
CREATE INDEX idx_tags_is_system ON tags(is_system);

CREATE TRIGGER update_tags_updated_at
    BEFORE UPDATE ON tags
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

-- Product Unit Tags Table
CREATE TABLE product_unit_tags (
    product_unit_id BIGINT NOT NULL REFERENCES product_units(id) ON DELETE CASCADE,
    tag_id BIGINT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (product_unit_id, tag_id)
);

CREATE INDEX idx_product_unit_tags_unit ON product_unit_tags(product_unit_id);
CREATE INDEX idx_product_unit_tags_tag ON product_unit_tags(tag_id);

-- Inventory Records Table
CREATE TABLE inventory_records (
    id BIGSERIAL PRIMARY KEY,
    product_id BIGINT NOT NULL REFERENCES products(id),
    record_type VARCHAR(10) NOT NULL CHECK (record_type IN ('IN', 'OUT')),
    quantity INTEGER NOT NULL CHECK (quantity > 0),
    unit_price DECIMAL(10, 2) NOT NULL,
    total_price DECIMAL(12, 2) NOT NULL,
    cost_after_transaction DECIMAL(10, 2),
    note TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_inventory_records_product_id ON inventory_records(product_id);
CREATE INDEX idx_inventory_records_record_type ON inventory_records(record_type);
CREATE INDEX idx_inventory_records_created_at ON inventory_records(created_at DESC);
CREATE INDEX idx_inventory_product_type_date ON inventory_records(product_id, record_type, created_at DESC);

CREATE TRIGGER update_inventory_records_updated_at
    BEFORE UPDATE ON inventory_records
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

-- Tier Prices Table
CREATE TABLE tier_prices (
    id BIGSERIAL PRIMARY KEY,
    product_unit_id BIGINT NOT NULL REFERENCES product_units(id) ON DELETE CASCADE,
    min_quantity INTEGER NOT NULL CHECK (min_quantity > 0),
    price DECIMAL(10, 2) NOT NULL CHECK (price >= 0),
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(product_unit_id, min_quantity)
);

CREATE INDEX idx_tier_prices_product_unit_id ON tier_prices(product_unit_id);
CREATE INDEX idx_tier_prices_min_quantity ON tier_prices(min_quantity);
CREATE INDEX idx_tier_prices_is_active ON tier_prices(is_active);

CREATE TRIGGER update_tier_prices_updated_at
    BEFORE UPDATE ON tier_prices
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

-- Pricing Rules Table
CREATE TABLE pricing_rules (
    id BIGSERIAL PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    target_type target_type_enum NOT NULL,
    target_id BIGINT NOT NULL,
    scope scope_enum NOT NULL,
    scope_id BIGINT,
    modifier_type modifier_type_enum NOT NULL,
    modifier_value DECIMAL(10, 4) NOT NULL,
    valid_from TIMESTAMPTZ,
    valid_until TIMESTAMPTZ,
    priority INTEGER NOT NULL DEFAULT 0,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK ((scope = 'GLOBAL' AND scope_id IS NULL) OR (scope != 'GLOBAL' AND scope_id IS NOT NULL)),
    CHECK ((modifier_type != 'PERCENTAGE') OR (modifier_value >= -100.0 AND modifier_value <= 100.0)),
    CHECK (valid_from IS NULL OR valid_until IS NULL OR valid_from < valid_until)
);

CREATE INDEX idx_pricing_rules_target ON pricing_rules(target_type, target_id);
CREATE INDEX idx_pricing_rules_scope ON pricing_rules(scope, scope_id);
CREATE INDEX idx_pricing_rules_priority ON pricing_rules(priority DESC);
CREATE INDEX idx_pricing_rules_valid_dates ON pricing_rules(valid_from, valid_until);
CREATE INDEX idx_pricing_rules_is_active ON pricing_rules(is_active);

CREATE TRIGGER update_pricing_rules_updated_at
    BEFORE UPDATE ON pricing_rules
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();


-- 4. Advanced Functions & Triggers

-- Function: Auto-update product cost price (Moving Weighted Average)
CREATE OR REPLACE FUNCTION update_product_cost_price()
RETURNS TRIGGER AS $$
DECLARE
    current_stock INTEGER;
    current_cost DECIMAL(10, 2);
    new_avg_cost DECIMAL(10, 2);
BEGIN
    -- Only update for IN records
    IF NEW.record_type = 'IN' THEN
        -- Get current stock and cost
        SELECT stock_quantity, cost_price
        INTO current_stock, current_cost
        FROM products
        WHERE id = NEW.product_id;

        -- Calculate moving weighted average
        -- Formula: new_avg_cost = (current_stock * current_cost + new_qty * new_unit_price) / (current_stock + new_qty)
        IF current_stock + NEW.quantity > 0 THEN
            new_avg_cost := (current_stock * current_cost + NEW.quantity * NEW.unit_price) / (current_stock + NEW.quantity);
        ELSE
            new_avg_cost := NEW.unit_price;
        END IF;

        -- Update product cost price
        UPDATE products
        SET cost_price = new_avg_cost
        WHERE id = NEW.product_id;

        -- Save snapshot to inventory_records
        NEW.cost_after_transaction := new_avg_cost;
    ELSE
        -- For OUT records, just snapshot the current cost
        SELECT cost_price
        INTO current_cost
        FROM products
        WHERE id = NEW.product_id;

        NEW.cost_after_transaction := current_cost;
    END IF;

    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trigger_update_cost_price
    BEFORE INSERT ON inventory_records
    FOR EACH ROW
    EXECUTE FUNCTION update_product_cost_price();

-- Function: Check customer group hierarchy (Prevent cycles)
CREATE OR REPLACE FUNCTION check_customer_group_hierarchy()
RETURNS TRIGGER AS $$
DECLARE
    current_parent_id BIGINT;
    depth_count INTEGER := 0;
    max_depth INTEGER := 10;
BEGIN
    IF NEW.parent_group_id IS NULL THEN
        RETURN NEW;
    END IF;

    IF NEW.id = NEW.parent_group_id THEN
        RAISE EXCEPTION 'Cannot set self as parent group';
    END IF;

    current_parent_id := NEW.parent_group_id;
    WHILE current_parent_id IS NOT NULL AND depth_count < max_depth LOOP
        IF current_parent_id = NEW.id THEN
            RAISE EXCEPTION 'Cycle detected in customer group hierarchy';
        END IF;

        SELECT parent_group_id INTO current_parent_id
        FROM customer_groups
        WHERE id = current_parent_id;

        depth_count := depth_count + 1;
    END LOOP;

    IF depth_count >= max_depth THEN
        RAISE EXCEPTION 'Customer group hierarchy depth exceeds limit (%)', max_depth;
    END IF;

    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trigger_check_customer_group_hierarchy
    BEFORE INSERT OR UPDATE ON customer_groups
    FOR EACH ROW
    EXECUTE FUNCTION check_customer_group_hierarchy();

-- Function: Get customer group ancestors
CREATE OR REPLACE FUNCTION get_customer_group_ancestors(group_id BIGINT)
RETURNS TABLE(id BIGINT, name VARCHAR, level INTEGER) AS $$
BEGIN
    RETURN QUERY
    WITH RECURSIVE group_tree AS (
        SELECT cg.id, cg.name, cg.parent_group_id, 0 AS level
        FROM customer_groups cg
        WHERE cg.id = group_id
        UNION ALL
        SELECT cg.id, cg.name, cg.parent_group_id, gt.level + 1
        FROM customer_groups cg
        INNER JOIN group_tree gt ON cg.id = gt.parent_group_id
    )
    SELECT group_tree.id, group_tree.name, group_tree.level
    FROM group_tree
    ORDER BY level;
END;
$$ LANGUAGE plpgsql;

-- Function: Get customer group descendants
CREATE OR REPLACE FUNCTION get_customer_group_descendants(group_id BIGINT)
RETURNS TABLE(id BIGINT, name VARCHAR, level INTEGER) AS $$
BEGIN
    RETURN QUERY
    WITH RECURSIVE group_tree AS (
        SELECT cg.id, cg.name, cg.parent_group_id, 0 AS level
        FROM customer_groups cg
        WHERE cg.id = group_id
        UNION ALL
        SELECT cg.id, cg.name, cg.parent_group_id, gt.level + 1
        FROM customer_groups cg
        INNER JOIN group_tree gt ON cg.parent_group_id = gt.id
    )
    SELECT group_tree.id, group_tree.name, group_tree.level
    FROM group_tree
    ORDER BY level;
END;
$$ LANGUAGE plpgsql;

-- Function: Get tier price
CREATE OR REPLACE FUNCTION get_tier_price(p_product_unit_id BIGINT, p_quantity INTEGER)
RETURNS DECIMAL(10, 2) AS $$
DECLARE
    tier_price DECIMAL(10, 2);
BEGIN
    SELECT price INTO tier_price
    FROM tier_prices
    WHERE product_unit_id = p_product_unit_id
      AND min_quantity <= p_quantity
      AND is_active = true
    ORDER BY min_quantity DESC
    LIMIT 1;

    RETURN tier_price;
END;
$$ LANGUAGE plpgsql;

-- Function: Validate tier price descending
CREATE OR REPLACE FUNCTION validate_tier_price_descending()
RETURNS TRIGGER AS $$
DECLARE
    higher_tier_price DECIMAL(10, 2);
BEGIN
    SELECT price INTO higher_tier_price
    FROM tier_prices
    WHERE product_unit_id = NEW.product_unit_id
      AND min_quantity > NEW.min_quantity
      AND price > NEW.price
      AND is_active = true
    LIMIT 1;

    IF higher_tier_price IS NOT NULL THEN
        RAISE WARNING 'Tier price suggestion: Higher quantity price (%) should be lower than current price (%)', higher_tier_price, NEW.price;
    END IF;

    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trigger_validate_tier_price
    BEFORE INSERT OR UPDATE ON tier_prices
    FOR EACH ROW
    EXECUTE FUNCTION validate_tier_price_descending();

-- Function: Calculate pricing rule priority
CREATE OR REPLACE FUNCTION calculate_pricing_rule_priority()
RETURNS TRIGGER AS $$
BEGIN
    -- Priority Logic:
    -- Group (1-4) + Customer (5-8)
    -- GLOBAL(1,5) + CATEGORY(2,6) + TAG(3,7) + PRODUCT(4,8)

    IF NEW.target_type = 'GROUP' THEN
        CASE NEW.scope
            WHEN 'GLOBAL' THEN NEW.priority := 2;
            WHEN 'CATEGORY' THEN NEW.priority := 3;
            WHEN 'TAG' THEN NEW.priority := 4;
            WHEN 'PRODUCT' THEN NEW.priority := 5;
        END CASE;
    ELSE -- CUSTOMER
        CASE NEW.scope
            WHEN 'GLOBAL' THEN NEW.priority := 6;
            WHEN 'CATEGORY' THEN NEW.priority := 7;
            WHEN 'TAG' THEN NEW.priority := 8;
            WHEN 'PRODUCT' THEN NEW.priority := 9;
        END CASE;
    END IF;

    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trigger_calculate_priority
    BEFORE INSERT OR UPDATE ON pricing_rules
    FOR EACH ROW
    EXECUTE FUNCTION calculate_pricing_rule_priority();

-- Function: Get applicable pricing rules
CREATE OR REPLACE FUNCTION get_applicable_pricing_rules(
    p_customer_id BIGINT,
    p_customer_group_id BIGINT,
    p_product_id BIGINT,
    p_category_id BIGINT,
    p_tag_ids BIGINT[]
)
RETURNS TABLE(
    rule_id BIGINT,
    rule_name VARCHAR,
    priority INTEGER,
    modifier_type modifier_type_enum,
    modifier_value DECIMAL
) AS $$
BEGIN
    RETURN QUERY
    SELECT
        pr.id,
        pr.name,
        pr.priority,
        pr.modifier_type,
        pr.modifier_value
    FROM pricing_rules pr
    WHERE pr.is_active = true
      AND (pr.valid_from IS NULL OR pr.valid_from <= NOW())
      AND (pr.valid_until IS NULL OR pr.valid_until >= NOW())
      AND (
          (pr.target_type = 'CUSTOMER' AND pr.target_id = p_customer_id) OR
          (pr.target_type = 'GROUP' AND pr.target_id = p_customer_group_id)
      )
      AND (
          pr.scope = 'GLOBAL' OR
          (pr.scope = 'CATEGORY' AND pr.scope_id = p_category_id) OR
          (pr.scope = 'TAG' AND pr.scope_id = ANY(p_tag_ids)) OR
          (pr.scope = 'PRODUCT' AND pr.scope_id = p_product_id)
      )
    ORDER BY pr.priority DESC
    LIMIT 1;
END;
$$ LANGUAGE plpgsql;

-- Function: Apply pricing modifier
CREATE OR REPLACE FUNCTION apply_pricing_modifier(
    base_price DECIMAL(10, 2),
    modifier_type modifier_type_enum,
    modifier_value DECIMAL(10, 4)
)
RETURNS DECIMAL(10, 2) AS $$
DECLARE
    final_price DECIMAL(10, 2);
BEGIN
    IF modifier_type = 'PERCENTAGE' THEN
        final_price := base_price * (1 + modifier_value / 100.0);
    ELSE
        final_price := base_price + modifier_value;
    END IF;

    IF final_price < 0 THEN
        final_price := 0;
    END IF;

    RETURN final_price;
END;
$$ LANGUAGE plpgsql;

-- 5. Seed Data

-- Admin User
INSERT INTO users (username, password_hash, permissions)
VALUES (
    'admin',
    '$2b$12$UEYjQNLfInSTKWfpPHNVbeHe620JLydNVMMJ37u5qRDnlbfKCOGjS',
    '["*"]'::jsonb
)
ON CONFLICT (username) DO NOTHING;

-- Default Customer Groups
INSERT INTO customer_groups (name, description, color) VALUES
    ('零售客户', '普通零售客户,基础定价', '#6B7280'),
    ('批发客户', '批量采购客户,批发价', '#3B82F6'),
    ('VIP客户', '高级客户,享受特殊优惠', '#8B5CF6'),
    ('企业客户', '企业合作伙伴,定制化定价', '#10B981')
ON CONFLICT (name) DO NOTHING;

-- Default Tags
INSERT INTO tags (name, color, is_system) VALUES
    ('新品', '#3B82F6', false),
    ('热销', '#EF4444', true),
    ('促销', '#F59E0B', false),
    ('限量', '#8B5CF6', false),
    ('推荐', '#10B981', false),
    ('进口', '#6366F1', false),
    ('有机', '#059669', false),
    ('季节限定', '#EC4899', false)
ON CONFLICT (name) DO NOTHING;
