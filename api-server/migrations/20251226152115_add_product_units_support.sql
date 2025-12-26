-- 添加产品单位支持
-- 支持多层级包装单位转换（如：个 -> 盒 -> 箱 -> 吨）

-- 1. 修改 products 表
-- 1.1 添加基本单位字段
ALTER TABLE products
ADD COLUMN base_unit VARCHAR(20) DEFAULT '个';

-- 为现有产品设置默认基本单位
UPDATE products SET base_unit = '个' WHERE base_unit IS NULL;

-- 设置 base_unit 为 NOT NULL
ALTER TABLE products ALTER COLUMN base_unit SET NOT NULL;

-- 1.2 barcode 改为可空（因为每个单位有自己的 barcode）
ALTER TABLE products ALTER COLUMN barcode DROP NOT NULL;

COMMENT ON COLUMN products.base_unit IS '产品的基本计量单位（如：个、kg、米）';
COMMENT ON COLUMN products.barcode IS '产品主条形码（可为空，具体条形码在 product_units 中）';

-- 2. 创建产品单位表
CREATE TABLE product_units (
    id BIGSERIAL PRIMARY KEY,
    product_id BIGINT NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    unit_name VARCHAR(20) NOT NULL,                    -- 单位名称（如"个"、"盒"、"箱"、"吨"）
    barcode VARCHAR(100),                              -- 该单位的条形码（每个包装单位有自己的码）
    conversion_factor DECIMAL(12, 4) NOT NULL,         -- 转换系数（相对于基本单位）
    level INT NOT NULL DEFAULT 0,                      -- 层级（0=基本单位，1=一级包装，2=二级包装...）
    description VARCHAR(100),                          -- 描述（如"100个/盒"）
    price_multiplier DECIMAL(10, 4) DEFAULT 1.0,       -- 价格系数（相对于基本单位价格）
    is_purchasable BOOLEAN DEFAULT true,               -- 是否可采购
    is_salable BOOLEAN DEFAULT true,                   -- 是否可销售
    is_default BOOLEAN DEFAULT false,                  -- 是否为默认单位
    is_active BOOLEAN DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    -- 确保同一产品的单位名称唯一
    UNIQUE(product_id, unit_name),

    -- 确保 barcode 在整个系统中唯一（如果有值的话）
    UNIQUE(barcode),

    -- 确保转换系数为正数
    CHECK (conversion_factor > 0),

    -- 确保价格系数为正数
    CHECK (price_multiplier > 0)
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

COMMENT ON TABLE product_units IS '产品单位表，支持多层级包装单位转换';
COMMENT ON COLUMN product_units.unit_name IS '单位名称';
COMMENT ON COLUMN product_units.barcode IS '该包装单位的条形码（不同包装可有不同码）';
COMMENT ON COLUMN product_units.conversion_factor IS '转换系数（该单位等于多少基本单位）';
COMMENT ON COLUMN product_units.level IS '包装层级（0=基本单位，数字越大层级越高）';
COMMENT ON COLUMN product_units.description IS '单位描述（如"100个/盒"）';
COMMENT ON COLUMN product_units.price_multiplier IS '价格系数（该单位的价格 = 基本单位价格 × conversion_factor × price_multiplier）';
COMMENT ON COLUMN product_units.is_purchasable IS '是否可用于采购';
COMMENT ON COLUMN product_units.is_salable IS '是否可用于销售';
COMMENT ON COLUMN product_units.is_default IS '是否为默认单位（用于显示和计算）';

-- 3. 为现有产品创建基本单位记录
-- 为所有现有产品创建一个基本单位（使用产品的原有 barcode）
INSERT INTO product_units (product_id, unit_name, barcode, conversion_factor, level, is_default, description)
SELECT
    id,
    base_unit,
    barcode,  -- 使用产品的原有 barcode
    1.0,
    0,
    true,
    '基本单位'
FROM products
WHERE is_active = true
ON CONFLICT (product_id, unit_name) DO NOTHING;

-- 4. 创建示例数据（可选，仅用于演示）
-- 假设有一个产品ID为1的"螺丝"，创建其包装单位层级
-- 注释掉，生产环境可删除
/*
-- 假设产品ID=1是螺丝
INSERT INTO product_units (product_id, unit_name, barcode, conversion_factor, level, description, is_default) VALUES
(1, '个', '1000000000001', 1, 0, '基本单位', true),
(1, '盒', '1000000000002', 100, 1, '100个/盒', false),
(1, '箱', '1000000000003', 2000, 2, '20盒/箱（2000个）', false),
(1, '吨', '1000000000004', 100000, 3, '50箱/吨（100000个）', false);
*/
