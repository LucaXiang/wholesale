-- 添加产品标签支持
-- 支持为产品单位添加多个标签(如:新品、热销、促销等)

-- 1. 创建标签表(预定义标签列表,管理员管理)
CREATE TABLE tags (
    id BIGSERIAL PRIMARY KEY,
    name VARCHAR(50) NOT NULL UNIQUE,
    color VARCHAR(7) NOT NULL,  -- Hex颜色格式 #RRGGBB
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    -- 确保颜色格式正确
    CHECK (color ~ '^#[0-9A-Fa-f]{6}$')
);

CREATE INDEX idx_tags_name ON tags(name);
CREATE INDEX idx_tags_is_active ON tags(is_active);

CREATE TRIGGER update_tags_updated_at
    BEFORE UPDATE ON tags
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

COMMENT ON TABLE tags IS '预定义产品标签(由管理员管理)';
COMMENT ON COLUMN tags.name IS '标签名称(系统唯一)';
COMMENT ON COLUMN tags.color IS '显示颜色(Hex格式 #RRGGBB)';
COMMENT ON COLUMN tags.is_active IS '软删除标志';

-- 2. 创建产品单位标签关联表(多对多)
CREATE TABLE product_unit_tags (
    product_unit_id BIGINT NOT NULL REFERENCES product_units(id) ON DELETE CASCADE,
    tag_id BIGINT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    PRIMARY KEY (product_unit_id, tag_id)
);

CREATE INDEX idx_product_unit_tags_unit ON product_unit_tags(product_unit_id);
CREATE INDEX idx_product_unit_tags_tag ON product_unit_tags(tag_id);

COMMENT ON TABLE product_unit_tags IS '产品单位与标签的多对多关联';
COMMENT ON COLUMN product_unit_tags.product_unit_id IS '产品单位ID';
COMMENT ON COLUMN product_unit_tags.tag_id IS '标签ID';

-- 3. 插入预定义标签
INSERT INTO tags (name, color) VALUES
    ('新品', '#3B82F6'),       -- 蓝色 Blue
    ('热销', '#EF4444'),       -- 红色 Red
    ('促销', '#F59E0B'),       -- 橙色 Orange
    ('限量', '#8B5CF6'),       -- 紫色 Purple
    ('推荐', '#10B981'),       -- 绿色 Green
    ('进口', '#6366F1'),       -- 靛蓝 Indigo
    ('有机', '#059669'),       -- 翡翠绿 Emerald
    ('季节限定', '#EC4899')    -- 粉色 Pink
ON CONFLICT (name) DO NOTHING;
