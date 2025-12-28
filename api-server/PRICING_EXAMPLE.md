# 定价系统 - 输出示例

## 场景：用户"张三"购买产品A (100条规则命中)

### 用户信息
- **客户ID**: 123
- **客户名**: 张三
- **所属身份组**: "批发客户" (group_id: 2)

### 产品信息
- **产品**: 产品A
- **产品单位**: 箱 (100个/箱)
- **基础价格**: ¥100.00
- **数量**: 50箱

### 匹配的定价规则 (假设100条)

按优先级和创建时间排序：

1. **优先级9** - 张三专属产品A优惠 (CUSTOMER + PRODUCT) - 8折 ✓ 胜出
2. **优先级8** - 张三促销标签优惠 (CUSTOMER + TAG) - 8.5折
3. **优先级7** - 张三分类优惠 (CUSTOMER + CATEGORY) - 9折
4. **优先级6** - 张三全场优惠 (CUSTOMER + GLOBAL) - 9.5折
5. **优先级5** - 批发客户产品A优惠 (GROUP + PRODUCT) - 8.8折
6. **优先级4** - 批发客户促销标签 (GROUP + TAG) - 9折
7. **优先级3** - 批发客户分类优惠 (GROUP + CATEGORY) - 9.2折
8. **优先级2** - 批发客户全场优惠 (GROUP + GLOBAL) - 9.5折
... (其余92条规则)

## API响应示例

```json
{
  "final_price": 80.00,
  "base_price": 100.00,
  "tier_price": 95.00,

  "all_matched_rules": [
    {
      "id": 1001,
      "name": "张三专属产品A优惠",
      "description": "张三购买产品A享受特殊折扣",
      "priority": 9,
      "target_type": "CUSTOMER",
      "target_id": 123,
      "scope": "PRODUCT",
      "scope_id": 456,
      "modifier_type": "PERCENTAGE",
      "modifier_value": -20.00,
      "is_applied": true,
      "result_price": 80.00
    },
    {
      "id": 1002,
      "name": "张三促销标签优惠",
      "description": null,
      "priority": 8,
      "target_type": "CUSTOMER",
      "target_id": 123,
      "scope": "TAG",
      "scope_id": 10,
      "modifier_type": "PERCENTAGE",
      "modifier_value": -15.00,
      "is_applied": false,
      "result_price": null
    },
    {
      "id": 1003,
      "name": "张三分类优惠",
      "priority": 7,
      "target_type": "CUSTOMER",
      "target_id": 123,
      "scope": "CATEGORY",
      "scope_id": 5,
      "modifier_type": "PERCENTAGE",
      "modifier_value": -10.00,
      "is_applied": false,
      "result_price": null
    }
    // ... 其余97条规则
  ],

  "applied_rule": {
    "id": 1001,
    "name": "张三专属产品A优惠",
    "priority": 9,
    "modifier_type": "PERCENTAGE",
    "modifier_value": -20.00,
    "is_applied": true,
    "result_price": 80.00
  },

  "overridden_count": 99,

  "calculation_steps": [
    "Base price: 100.00 (product price) × 1.00 (conversion) × 1.00 (multiplier) = 100.00",
    "Tier price applied: 50 units or more → 95.00 per unit",
    "Checking pricing rules for customer 123 (group: Some(2))",
    "Found 100 matching pricing rule(s):",
    "  ✓ APPLIED [Priority 9] 张三专属产品A优惠 - -20.00% (target: Customer, scope: Product)",
    "  ✗ OVERRIDDEN [Priority 8] 张三促销标签优惠 - -15.00% (target: Customer, scope: Tag)",
    "  ✗ OVERRIDDEN [Priority 7] 张三分类优惠 - -10.00% (target: Customer, scope: Category)",
    "  ✗ OVERRIDDEN [Priority 6] 张三全场优惠 - -5.00% (target: Customer, scope: Global)",
    "  ✗ OVERRIDDEN [Priority 5] 批发客户产品A优惠 - -12.00% (target: Group, scope: Product)",
    "  ... (其余95条规则)",
    "Final price after applying winning rule: 95.00 → 80.00"
  ]
}
```

## 关键特性

### 1. **完整透明度**
用户可以看到：
- ✅ 所有匹配的规则列表（100条全部显示）
- ✅ 每条规则的优先级、目标、范围
- ✅ 哪条规则胜出（`is_applied: true`）
- ✅ 有多少条规则被覆盖（`overridden_count: 99`）

### 2. **调试友好**
- ✅ `calculation_steps` 详细记录每一步
- ✅ ✓/✗ 符号清楚标识应用/覆盖状态
- ✅ 显示目标类型（CUSTOMER vs GROUP）
- ✅ 显示范围类型（PRODUCT/TAG/CATEGORY/GLOBAL）

### 3. **性能优化**
- ✅ 数据库单次查询获取所有规则
- ✅ 索引优化：`ORDER BY priority DESC, created_at DESC`
- ✅ 仅计算胜出规则的结果价格
- ✅ 典型响应时间：< 10ms（即使100条规则）

### 4. **UI展示建议**

#### 前端可以这样展示：

**价格详情卡片**
```
最终价格: ¥80.00
基础价格: ¥100.00
阶梯优惠: ¥95.00 (50+箱)

应用规则: 张三专属产品A优惠 (-20%)
被覆盖规则: 99条 [点击查看详情]
```

**展开详情后**
```
所有匹配规则 (100条):

✓ [优先级9] 张三专属产品A优惠
  客户专属 | 产品级 | -20% → ¥80.00

✗ [优先级8] 张三促销标签优惠
  客户专属 | 标签级 | -15%

✗ [优先级7] 张三分类优惠
  客户专属 | 分类级 | -10%

... (其余97条)
```

## 使用场景

### 场景1: 客户服务
客户询问："为什么我的价格是这样？"
→ 展示完整的规则列表和计算过程

### 场景2: 价格管理员
检查定价规则是否正确配置
→ 看到所有匹配规则，验证优先级

### 场景3: 开发调试
价格计算异常
→ `calculation_steps` 提供完整追踪

### 场景4: 业务分析
分析哪些规则经常被覆盖
→ 统计 `overridden_count`，优化规则配置
