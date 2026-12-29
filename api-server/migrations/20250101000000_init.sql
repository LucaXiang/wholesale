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
    permissions JSONB NOT NULL DEFAULT '[]' CHECK (jsonb_typeof(permissions) = 'array' AND NOT jsonb_path_exists(permissions, '$[*] ? (@.type() != "string")')),
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE sessions (
    id UUID PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    expires_at TIMESTAMPTZ NOT NULL
);
CREATE INDEX sessions_by_user ON sessions(user_id);
CREATE INDEX sessions_by_expiry ON sessions(expires_at);
CREATE FUNCTION revoke_sessions() RETURNS TRIGGER AS $$
BEGIN
    DELETE FROM sessions WHERE user_id = NEW.id;
    RETURN NULL;
END;
$$ LANGUAGE plpgsql;
CREATE TRIGGER revoke_sessions AFTER UPDATE OF permissions, password_hash, is_active
    ON users FOR EACH ROW EXECUTE FUNCTION revoke_sessions();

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
    price DECIMAL(10, 2) NOT NULL CHECK (price >= 0),
    cost_price DECIMAL(10, 2) NOT NULL DEFAULT 0 CHECK (cost_price >= 0),
    stock_quantity INTEGER NOT NULL DEFAULT 0 CHECK (stock_quantity >= 0),
    sub_category VARCHAR(100),
    base_unit VARCHAR(20) NOT NULL DEFAULT '个',
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_products_supplier_id ON products(supplier_id);
CREATE INDEX idx_products_category_id ON products(category_id);
CREATE INDEX idx_products_is_active ON products(is_active);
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
    unit_name VARCHAR(20) NOT NULL CHECK (btrim(unit_name) <> ''),
    barcode VARCHAR(100),
    conversion_factor DECIMAL(12, 4) NOT NULL CHECK (conversion_factor > 0),
    level INT NOT NULL DEFAULT 0,
    description VARCHAR(100),
    price_multiplier DECIMAL(10, 4) NOT NULL DEFAULT 1.0 CHECK (price_multiplier > 0),
    is_purchasable BOOLEAN NOT NULL DEFAULT true,
    is_salable BOOLEAN NOT NULL DEFAULT true,
    is_default BOOLEAN NOT NULL DEFAULT false,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(product_id, unit_name),
    UNIQUE(barcode)
);

CREATE INDEX idx_product_units_product_id ON product_units(product_id);
CREATE INDEX idx_product_units_level ON product_units(level);
CREATE UNIQUE INDEX one_default_unit ON product_units(product_id) WHERE is_default AND is_active;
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

CREATE INDEX idx_product_unit_tags_tag ON product_unit_tags(tag_id);

-- 每个收款请求唯一。小票、退款和重试都依据成交时的快照。
CREATE TABLE retail_sales (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    request_id UUID NOT NULL UNIQUE,
    request JSONB NOT NULL,
    operator_id BIGINT NOT NULL,
    cashier TEXT NOT NULL,
    customer_name TEXT NOT NULL,
    payment TEXT NOT NULL CHECK (payment IN ('cash','card')),
    total NUMERIC(22,2) NOT NULL CHECK (total > 0),
    received NUMERIC(22,2) NOT NULL CHECK (received >= total AND (payment='cash' OR received=total)),
    change_due NUMERIC(22,2) GENERATED ALWAYS AS (received-total) STORED NOT NULL,
    lines JSONB NOT NULL CHECK (jsonb_array_length(lines) BETWEEN 1 AND 50),
    created_at TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp(),
    refunded_at TIMESTAMPTZ,
    refunded_by TEXT,
    refund_reason TEXT,
    CHECK ((refunded_at IS NULL AND refunded_by IS NULL AND refund_reason IS NULL)
        OR (refunded_at IS NOT NULL AND refunded_by IS NOT NULL AND refund_reason IS NOT NULL))
);
CREATE INDEX retail_sales_time ON retail_sales(created_at);
CREATE INDEX retail_refund_time ON retail_sales(refunded_at) WHERE refunded_at IS NOT NULL;

-- Inventory Records Table
CREATE TABLE inventory_records (
    id BIGSERIAL PRIMARY KEY,
    sale_id BIGINT REFERENCES retail_sales(id),
    reversal_of BIGINT UNIQUE REFERENCES inventory_records(id),
    CHECK ((reversal_of IS NULL AND (sale_id IS NULL OR record_type='OUT')) OR
           (reversal_of IS NOT NULL AND sale_id IS NOT NULL AND record_type='IN')),
    product_id BIGINT NOT NULL REFERENCES products(id),
    product_unit_id BIGINT REFERENCES product_units(id) ON DELETE RESTRICT,
    record_type VARCHAR(10) NOT NULL CHECK (record_type IN ('IN', 'OUT')),
    quantity INTEGER NOT NULL CHECK (quantity > 0),
    unit_name VARCHAR(20) NOT NULL,
    factor NUMERIC(12,4) NOT NULL CHECK (factor > 0 AND mod(quantity * factor, 1) = 0),
    base_quantity INTEGER GENERATED ALWAYS AS ((quantity * factor)::INTEGER) STORED NOT NULL,
    unit_price NUMERIC(10,2) NOT NULL CHECK (unit_price >= 0),
    total_price NUMERIC(20,2) GENERATED ALWAYS AS (quantity * unit_price) STORED NOT NULL,
    stock_before INTEGER NOT NULL,
    cost_before NUMERIC(10,2) NOT NULL,
    cost_after_transaction DECIMAL(10, 2),
    note TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE UNIQUE INDEX sale_inventory_unit ON inventory_records(sale_id, product_unit_id, record_type)
    WHERE sale_id IS NOT NULL;

-- Only the replay trigger can change cost and balance snapshots of booked retail movements.
CREATE FUNCTION protect_sale_movement() RETURNS TRIGGER AS $$
BEGIN
    IF OLD.sale_id IS NOT NULL THEN
        RAISE EXCEPTION 'Booked movement' USING ERRCODE='23514', CONSTRAINT='booked_movement';
    END IF;
    IF TG_OP='DELETE' THEN RETURN OLD; END IF;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;
CREATE TRIGGER protect_sale BEFORE DELETE OR UPDATE OF sale_id, product_unit_id, product_id,
    reversal_of, quantity, unit_price, unit_name, factor, record_type, note ON inventory_records
    FOR EACH ROW EXECUTE FUNCTION protect_sale_movement();

CREATE INDEX idx_inventory_records_product_id ON inventory_records(product_id, id);
CREATE INDEX idx_inventory_records_record_type ON inventory_records(record_type);
CREATE INDEX idx_inventory_records_created_at ON inventory_records(created_at DESC, id DESC);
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
-- 每条记录保存成交单位及换算率。后续修改包装规格不会改写历史。
-- API 在分配流水号前锁住商品行，同一商品按 id 串行入账。
CREATE FUNCTION prepare_inventory_record() RETURNS TRIGGER AS $$
BEGIN
    IF NEW.reversal_of IS NOT NULL THEN
        SELECT unit_name, factor INTO NEW.unit_name, NEW.factor FROM inventory_records
        WHERE id=NEW.reversal_of AND sale_id=NEW.sale_id AND record_type='OUT'
          AND product_id=NEW.product_id AND product_unit_id=NEW.product_unit_id
          AND quantity=NEW.quantity AND unit_price=NEW.unit_price;
    ELSIF NEW.product_unit_id IS NULL THEN
        SELECT base_unit, 1 INTO NEW.unit_name, NEW.factor
        FROM products WHERE id = NEW.product_id AND is_active;
    ELSE
        SELECT unit_name, conversion_factor INTO NEW.unit_name, NEW.factor
        FROM product_units
        WHERE id = NEW.product_unit_id AND product_id = NEW.product_id AND is_active
          AND CASE NEW.record_type WHEN 'IN' THEN is_purchasable ELSE is_salable END
        FOR SHARE;
    END IF;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'Invalid inventory unit' USING ERRCODE = '23514', CONSTRAINT = 'inventory_unit';
    END IF;
    SELECT stock_quantity, cost_price INTO NEW.stock_before, NEW.cost_before
    FROM products WHERE id = NEW.product_id FOR UPDATE;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER prepare_inventory BEFORE INSERT ON inventory_records
    FOR EACH ROW EXECUTE FUNCTION prepare_inventory_record();

-- 新增只计算当笔。历史更正从原快照开始，重算本商品受影响的后续流水。
CREATE FUNCTION post_inventory() RETURNS TRIGGER AS $$
DECLARE
    movement inventory_records%ROWTYPE;
    origin inventory_records%ROWTYPE;
    balance INTEGER;
    avg_cost NUMERIC(10,2);
BEGIN
    IF TG_OP = 'INSERT' THEN origin := NEW; ELSE origin := OLD; END IF;
    balance := origin.stock_before;
    avg_cost := origin.cost_before;
    FOR movement IN
        SELECT * FROM inventory_records
        WHERE product_id = origin.product_id AND id >= origin.id ORDER BY id
    LOOP
        movement.stock_before := balance;
        movement.cost_before := avg_cost;
        IF movement.record_type = 'IN' THEN
            -- 退货按原销售时的成本回库，票面单价保留实际退款金额。
            avg_cost := (balance * avg_cost + CASE WHEN movement.reversal_of IS NULL THEN movement.total_price
                ELSE movement.base_quantity * (SELECT cost_before FROM inventory_records WHERE id=movement.reversal_of)
                END) / (balance + movement.base_quantity);
            balance := balance + movement.base_quantity;
        ELSE
            balance := balance - movement.base_quantity;
            IF balance < 0 THEN
                RAISE EXCEPTION 'Insufficient stock' USING ERRCODE = '23514', CONSTRAINT = 'inventory_balance';
            END IF;
        END IF;
        UPDATE inventory_records SET stock_before = movement.stock_before,
            cost_before = movement.cost_before, cost_after_transaction = avg_cost
        WHERE id = movement.id;
    END LOOP;
    UPDATE products SET stock_quantity = balance, cost_price = avg_cost WHERE id = origin.product_id;
    RETURN NULL;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER post_inventory AFTER INSERT OR DELETE OR UPDATE OF record_type, quantity, unit_price
    ON inventory_records FOR EACH ROW EXECUTE FUNCTION post_inventory();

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
    ORDER BY group_tree.level;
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
    ORDER BY group_tree.level;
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
    -- Base (0), tier (1), group (2-5), customer (6-9).
    -- Within each target: GLOBAL < CATEGORY < TAG < PRODUCT.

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
RETURNS SETOF pricing_rules LANGUAGE sql STABLE AS $$
    SELECT pr.*
    FROM pricing_rules pr
    WHERE pr.is_active = true
      AND (pr.valid_from IS NULL OR pr.valid_from <= NOW())
      AND (pr.valid_until IS NULL OR pr.valid_until >= NOW())
      AND (
          (pr.target_type = 'CUSTOMER' AND pr.target_id = p_customer_id) OR
          (pr.target_type = 'GROUP' AND pr.target_id IN (
              SELECT ancestor.id FROM get_customer_group_ancestors(p_customer_group_id) ancestor
              JOIN customer_groups g ON g.id=ancestor.id WHERE g.is_active
          ))
      )
      AND (
          pr.scope = 'GLOBAL' OR
          (pr.scope = 'CATEGORY' AND pr.scope_id = p_category_id) OR
          (pr.scope = 'TAG' AND pr.scope_id = ANY(p_tag_ids)) OR
          (pr.scope = 'PRODUCT' AND pr.scope_id = p_product_id)
      )
    ORDER BY pr.priority DESC, pr.created_at DESC, pr.id DESC;
$$;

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

-- 报价草稿只保存成交快照，不预留库存。
CREATE TABLE order_drafts (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    customer_id BIGINT REFERENCES customers(id) ON DELETE SET NULL,
    customer_name VARCHAR(255) NOT NULL,
    created_by BIGINT REFERENCES users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE order_lines (
    draft_id BIGINT NOT NULL REFERENCES order_drafts(id) ON DELETE CASCADE,
    position SMALLINT NOT NULL CHECK (position >= 0),
    product_unit_id BIGINT REFERENCES product_units(id) ON DELETE SET NULL,
    product_name VARCHAR(255) NOT NULL,
    unit_name VARCHAR(20) NOT NULL,
    quantity INTEGER NOT NULL CHECK (quantity > 0),
    unit_price NUMERIC(18,2) NOT NULL CHECK (unit_price >= 0),
    PRIMARY KEY (draft_id,position),
    UNIQUE (draft_id,product_unit_id)
);
