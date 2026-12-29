-- 5. Seed Data

-- Admin User
INSERT INTO users (username, password_hash, permissions)
VALUES (
    'admin',
    '$2b$12$UEYjQNLfInSTKWfpPHNVbeHe620JLydNVMMJ37u5qRDnlbfKCOGjS',
    '["*"]'::jsonb
);

-- Insert Test Data for Customer Groups
INSERT INTO customer_groups (name, description, color, is_active)
VALUES
    ('普通会员', '默认注册客户', '#808080', true),
    ('批发客户', '享有批发价格的客户', '#0000FF', true),
    ('VIP客户', '高价值客户', '#FFD700', true)
ON CONFLICT (name) DO NOTHING;

-- Insert Test Data for Customers
DO $$
DECLARE
    group_normal_id BIGINT;
    group_wholesale_id BIGINT;
    group_vip_id BIGINT;
BEGIN
    SELECT id INTO group_normal_id FROM customer_groups WHERE name = '普通会员';
    SELECT id INTO group_wholesale_id FROM customer_groups WHERE name = '批发客户';
    SELECT id INTO group_vip_id FROM customer_groups WHERE name = 'VIP客户';

    IF NOT EXISTS (SELECT 1 FROM customers WHERE name = '张三便利店') THEN
        INSERT INTO customers (name, contact_person, phone, email, address, nif, city, country, customer_group_id, is_active)
        VALUES ('张三便利店', '张三', '13800138000', 'zhangsan@example.com', '北京市朝阳区某街道1号', '110101123456789', '北京', '中国', group_normal_id, true);
    END IF;

    IF NOT EXISTS (SELECT 1 FROM customers WHERE name = '李四连锁超市') THEN
        INSERT INTO customers (name, contact_person, phone, email, address, nif, city, country, customer_group_id, is_active)
        VALUES ('李四连锁超市', '李四', '13900139000', 'lisi@example.com', '上海市浦东新区某路88号', '310115987654321', '上海', '中国', group_wholesale_id, true);
    END IF;

    IF NOT EXISTS (SELECT 1 FROM customers WHERE name = '王五精品店') THEN
        INSERT INTO customers (name, contact_person, phone, email, address, nif, city, country, customer_group_id, is_active)
        VALUES ('王五精品店', '王五', '13700137000', 'wangwu@example.com', '广州市天河区某大厦', '440106111222333', '广州', '中国', group_vip_id, true);
    END IF;
END $$;

-- Insert Test Data for Categories
INSERT INTO categories (name, description, is_active)
VALUES
    ('食品饮料', '包括各种零食、饮料等', true),
    ('家居用品', '日常生活用品', true),
    ('电子产品', '数码配件及小家电', true)
ON CONFLICT (name) DO NOTHING;

-- Insert Test Data for Suppliers and Products
DO $$
DECLARE
    supplier_id BIGINT;
    cat_food_id BIGINT;
    cat_home_id BIGINT;
    cat_elec_id BIGINT;
    prod_cola_id BIGINT;
BEGIN
    -- Get Supplier ID (Create if not exists)
    SELECT id INTO supplier_id FROM suppliers WHERE name = '主要供应商' LIMIT 1;
    IF supplier_id IS NULL THEN
        INSERT INTO suppliers (name, contact_person, phone, email, address, is_active)
        VALUES ('主要供应商', '供货商张总', '13600136000', 'supplier@example.com', '深圳市南山区科技园', true)
        RETURNING id INTO supplier_id;
    END IF;

    -- Get Category IDs
    SELECT id INTO cat_food_id FROM categories WHERE name = '食品饮料';
    SELECT id INTO cat_home_id FROM categories WHERE name = '家居用品';
    SELECT id INTO cat_elec_id FROM categories WHERE name = '电子产品';

    -- Product 1: Cola
    IF NOT EXISTS (SELECT 1 FROM products WHERE sku = 'SKU001') THEN
        INSERT INTO products (supplier_id, category_id, name, sku, product_id, barcode, description, tax_rate, price, cost_price, stock_quantity, base_unit, is_active)
        VALUES (supplier_id, cat_food_id, '可口可乐 330ml', 'SKU001', 10001, '6900000000001', '经典口味碳酸饮料', 0, 3.00, 2.00, 1000, '罐', true)
        RETURNING id INTO prod_cola_id;

        -- Create default unit (1:1)
        INSERT INTO product_units (product_id, unit_name, conversion_factor, level, is_default, price_multiplier, barcode)
        VALUES (prod_cola_id, '罐', 1.0, 0, true, 1.0, '6900000000001');

        -- Create a multi-pack unit (e.g., 6-pack)
        INSERT INTO product_units (product_id, unit_name, conversion_factor, level, is_default, price_multiplier, barcode)
        VALUES (prod_cola_id, '排(6罐)', 6.0, 1, false, 1.0, '6900000000011');

         -- Create a case unit (e.g., 24-pack)
        INSERT INTO product_units (product_id, unit_name, conversion_factor, level, is_default, price_multiplier, barcode)
        VALUES (prod_cola_id, '箱(24罐)', 24.0, 2, false, 1.0, '6900000000012');
    END IF;

    -- Product 2: Noodles
    IF NOT EXISTS (SELECT 1 FROM products WHERE sku = 'SKU002') THEN
        INSERT INTO products (supplier_id, category_id, name, sku, product_id, barcode, description, tax_rate, price, cost_price, stock_quantity, base_unit, is_active)
        VALUES (supplier_id, cat_food_id, '康师傅红烧牛肉面', 'SKU002', 10002, '6900000000002', '方便面袋装', 0, 2.50, 1.50, 500, '袋', true)
        RETURNING id INTO prod_cola_id; -- Reuse variable

        -- Create default unit (1:1)
        INSERT INTO product_units (product_id, unit_name, conversion_factor, level, is_default, price_multiplier, barcode)
        VALUES (prod_cola_id, '袋', 1.0, 0, true, 1.0, '6900000000002');

        INSERT INTO product_units (product_id, unit_name, conversion_factor, level, is_default, price_multiplier)
        VALUES (prod_cola_id, '箱(24袋)', 24.0, 1, false, 0.95); -- 5% discount for box
    END IF;

    -- Product 3: Towel
    IF NOT EXISTS (SELECT 1 FROM products WHERE sku = 'SKU003') THEN
        INSERT INTO products (supplier_id, category_id, name, sku, product_id, barcode, description, tax_rate, price, cost_price, stock_quantity, base_unit, is_active)
        VALUES (supplier_id, cat_home_id, '全棉毛巾', 'SKU003', 10003, '6900000000003', '柔软吸水', 0, 15.00, 8.00, 200, '条', true)
        RETURNING id INTO prod_cola_id; -- Reuse variable

        -- Create default unit (1:1)
        INSERT INTO product_units (product_id, unit_name, conversion_factor, level, is_default, price_multiplier, barcode)
        VALUES (prod_cola_id, '条', 1.0, 0, true, 1.0, '6900000000003');
    END IF;

    -- Product 4: USB Cable
    IF NOT EXISTS (SELECT 1 FROM products WHERE sku = 'SKU004') THEN
        INSERT INTO products (supplier_id, category_id, name, sku, product_id, barcode, description, tax_rate, price, cost_price, stock_quantity, base_unit, is_active)
        VALUES (supplier_id, cat_elec_id, 'USB数据线 Type-C', 'SKU004', 10004, '6900000000004', '快充数据线', 0, 25.00, 10.00, 300, '根', true)
        RETURNING id INTO prod_cola_id; -- Reuse variable

        -- Create default unit (1:1)
        INSERT INTO product_units (product_id, unit_name, conversion_factor, level, is_default, price_multiplier, barcode)
        VALUES (prod_cola_id, '根', 1.0, 0, true, 1.0, '6900000000004');
    END IF;
END $$;
