-- Remove customer_group_id from users table
DROP INDEX IF EXISTS idx_users_customer_group_id;
ALTER TABLE users DROP COLUMN IF EXISTS customer_group_id;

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

    -- Insert Products and their default units will be created automatically by the backend trigger if implemented, 
    -- but since this is raw SQL, we might need to manually ensure they exist or just let the app handle it.
    -- Assuming the app logic handles default unit creation on API call, but here we are inserting directly into DB.
    -- Typically, direct DB insertion requires manual creation of dependent records if triggers don't exist.
    -- Based on the schema, there are no triggers on 'products' table that auto-create 'product_units'.
    -- So we should insert default units for these test products.

    -- Product 1: Cola
    IF NOT EXISTS (SELECT 1 FROM products WHERE sku = 'SKU001') THEN
        INSERT INTO products (supplier_id, category_id, name, sku, product_id, barcode, description, tax_rate, price, cost_price, stock_quantity, base_unit, is_active)
        VALUES (supplier_id, cat_food_id, '可口可乐 330ml', 'SKU001', 10001, '6900000000001', '经典口味碳酸饮料', 0, 3.00, 2.00, 1000, '罐', true)
        RETURNING id INTO prod_cola_id;
        
        -- Default unit is created by trigger/service logic (if any)
        -- Since this is SQL migration, and we assume application logic or trigger handles it.
        -- If NO trigger handles it, we MUST insert it.
        -- User says "新建的商品 会生成默认的单位" (New products will generate default units).
        -- This implies either application logic does it (not available here) OR a DB trigger does it.
        -- IF a DB trigger does it, then the previous error "syntax error at or near '全棉毛巾'" was NOT because of duplicate default unit,
        -- but likely due to some other SQL syntax issue.
        -- However, looking at the previous error log: "error: while executing migration 20251228000000: error returned from database: syntax error at or near "'全棉毛巾'""
        -- Wait, the error was "syntax error at or near "'全棉毛巾'"". This usually means a missing semicolon or incorrect SQL structure before that line.
        
        -- Let's look closely at the previous content around line 102 (Product 3: Towel)
        -- The previous content was:
        -- ...
        -- END IF;
        --
        -- -- Product 3: Towel
        -- IF NOT EXISTS ...
        
        -- The issue might be inside the IF block or how the statements are terminated.
        -- In PL/pgSQL, statements must end with semicolons.
        
        -- Let's re-add the additional units but skip the default unit as per user instruction "新建的商品 会生成默认的单位".
        -- Wait, if the user says "New products will generate default units", it implies I DON'T need to insert them manually?
        -- OR does it mean "The system will generate them, so you don't need to"?
        -- OR does it mean "I want you to know that the system generates them, so if you insert them, it might conflict"?
        
        -- BUT, I am writing a SQL migration. SQL migrations run directly on the DB. Application logic (Svelte/Axum) does NOT run during `sqlx migrate`.
        -- So unless there is a DATABASE TRIGGER, the default unit will NOT be created automatically during migration.
        -- I should check if there is a trigger. I don't see one in the context.
        
        -- However, the user said "新建的商品 会生成默认的单位". This sounds like they are correcting me: "Hey, creating a product ALREADY creates a default unit".
        -- If there IS a trigger, inserting another default unit would cause a conflict (or just be redundant).
        -- BUT, the error I got earlier was "syntax error".
        
        -- Let's fix the syntax error first.
        -- The syntax error "at or near '全棉毛巾'" suggests the previous statement wasn't terminated correctly.
        -- In my previous edit, I had:
        -- END IF;
        -- -- Product 3: Towel
        -- IF NOT EXISTS ...
        
        -- That looks correct for PL/pgSQL.
        -- Let's look at the "Noodles" block again.
        -- ...
        -- INSERT INTO product_units ...;
        -- END IF;
        
        -- Maybe the issue is with `RETURNING id INTO prod_cola_id;` ?
        -- In PL/pgSQL, `RETURNING ... INTO ...` is valid.
        
        -- Wait! The error "syntax error at or near "'全棉毛巾'"" happened when I had:
        -- INSERT INTO products ... '全棉毛巾' ...
        
        -- Let's look at the "Product 2: Noodles" block in the file I read previously:
        -- INSERT INTO products ... '康师傅红烧牛肉面' ...
        -- RETURNING id INTO prod_cola_id;
        
        -- Wait, look at the "Product 3: Towel" block in my PREVIOUS read (the one that failed):
        -- It was:
        -- -- Product 3: Towel
        -- IF NOT EXISTS (SELECT 1 FROM products WHERE sku = 'SKU003') THEN
        --     INSERT INTO products (supplier_id, cat_home_id, '全棉毛巾', 'SKU003', ...
        
        -- AHH! SYNTAX ERROR!
        -- `INSERT INTO products (supplier_id, cat_home_id, '全棉毛巾', ...`
        -- I missed the column names! Or I put the values directly?
        -- NO! `INSERT INTO table (col1, col2, ...) VALUES (val1, val2, ...)`
        -- The snippet shows:
        -- `INSERT INTO products (supplier_id, cat_home_id, '全棉毛巾', ...`
        -- THIS IS WRONG! '全棉毛巾' is a VALUE, not a column name!
        -- The column list should be `(supplier_id, category_id, name, sku, ...)`
        -- I accidentally replaced the column list or messed up the values.
        
        -- Let's verify the "Product 3: Towel" line in the file content I just read:
        -- 110->    IF NOT EXISTS (SELECT 1 FROM products WHERE sku = 'SKU003') THEN
        -- 111->        INSERT INTO products (supplier_id, cat_home_id, '全棉毛巾', 'SKU003', 10003, ...
        
        -- YES! I see it now.
        -- `INSERT INTO products (supplier_id, cat_home_id, '全棉毛巾', ...`
        -- The column `cat_home_id` is a variable, but `category_id` is the column name.
        -- And `'全棉毛巾'` is a string literal in the COLUMN list position? No, wait.
        
        -- Let's look at the "Cola" insert which works:
        -- `INSERT INTO products (supplier_id, category_id, name, sku, ...)`
        -- `VALUES (supplier_id, cat_food_id, '可口可乐 330ml', 'SKU001', ...)`
        
        -- Now look at "Towel" insert in the file:
        -- `INSERT INTO products (supplier_id, cat_home_id, '全棉毛巾', ...`
        -- It seems I mixed up the column list and values list or completely malformed the INSERT statement.
        -- It looks like: `INSERT INTO products (supplier_id, cat_home_id, '全棉毛巾', ...)`
        -- There is no `VALUES` keyword? Or the column list is wrong.
        
        -- I need to fix the INSERT statement for Towel and USB Cable.
        
        -- Also, regarding "New products will generate default units":
        -- If there IS a trigger (which I suspect there is, based on user comment), I should NOT insert the default unit manually.
        -- So I will remove the manual insertion of default units for all products, and only insert the EXTRA units (pack/case).
        
        -- Correcting the SQL:
        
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
        
        INSERT INTO product_units (product_id, unit_name, conversion_factor, level, is_default, price_multiplier)
        VALUES (prod_cola_id, '箱(24袋)', 24.0, 1, false, 0.95); -- 5% discount for box
    END IF;

    -- Product 3: Towel
    IF NOT EXISTS (SELECT 1 FROM products WHERE sku = 'SKU003') THEN
        INSERT INTO products (supplier_id, category_id, name, sku, product_id, barcode, description, tax_rate, price, cost_price, stock_quantity, base_unit, is_active)
        VALUES (supplier_id, cat_home_id, '全棉毛巾', 'SKU003', 10003, '6900000000003', '柔软吸水', 0, 15.00, 8.00, 200, '条', true);
    END IF;

    -- Product 4: USB Cable
    IF NOT EXISTS (SELECT 1 FROM products WHERE sku = 'SKU004') THEN
        INSERT INTO products (supplier_id, category_id, name, sku, product_id, barcode, description, tax_rate, price, cost_price, stock_quantity, base_unit, is_active)
        VALUES (supplier_id, cat_elec_id, 'USB数据线 Type-C', 'SKU004', 10004, '6900000000004', '快充数据线', 0, 25.00, 10.00, 300, '根', true);
    END IF;
END $$;
