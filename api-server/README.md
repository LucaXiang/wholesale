# 螃蟹零售 API

独立进程和桌面内嵌服务复用 `ApiServer`、Axum 路由、定价服务及 SQLx 仓储。在仓库根目录执行 `pnpm dev:api` 或 `cargo run --locked -p api-server`。环境配置、首次引导、演示数据及测试见[项目入口](../README.md)。

## 连接和会话

默认地址为 `http://127.0.0.1:3000/api`。使用 JSON。除登录和健康检查外，发送 `Authorization: Bearer <token>`。服务端校验签名、有效期和数据库会话。修改密码、权限或激活状态将撤销该用户的会话。服务端为请求分配 `x-request-id`。

| 请求 | 行为 |
| --- | --- |
| `GET /health` | 服务状态及版本 |
| `POST /auth/login` | 输入 `username` 和 `password`，返回 `token`、`user`、Unix 秒 `expires_at` |
| `GET /auth/me` | 当前用户和授权 |
| `POST /auth/logout` | 删除本次登录对应的会话 |

权限按资源和动作匹配，例如 `products:read`、`inventory:*`。全局 `*` 才能管理用户。前端按权限决定入口，后端独立判断。业务错误包含 `error.code`、`error.message` 和 `error.status`。无效凭据返回 401，权限不足返回 403，冲突返回 409。提取器拒绝的不合法 JSON 或查询参数可能返回纯文本 4xx。

## 业务资源

路径均相对 `/api`。完整方法表见 [路由注册](src/api/mod.rs)，请求及响应字段见 [DTO](src/dto)。

| 资源 | 路径和用法 |
| --- | --- |
| 商品档案 | `/products`、`/categories`、`/suppliers`、`/tags`。商品 `id` 为内部主键，`product_id` 为业务编号。创建商品同时创建基础单位 |
| 包装与阶梯 | `/product-units/product/{id}`、`/product-units/barcode/{barcode}`、`/tier-prices`。规格携带的阶梯价与规格在同一事务提交 |
| 往来和定价 | `/customers`、`/customer-groups`、`/pricing-rules`。客户与客户组是不同的定价目标 |
| 库存 | `/inventory-records` 支持查询和登记，`/inventory-records/{id}` 支持查看、更正、删除。使用 `inventory` 资源的权限 |
| 工作台 | `GET /overview` 按分类汇总在用商品数、缺货数和库存成本，需 `products:read` |
| 订单草稿 | `GET /orders` 返回最新 100 张，`POST /orders` 保存报价快照，`DELETE /orders/{id}` 删除草稿 |
| 用户 | `/users` 支持管理员创建、修改权限、重设密码和删除账号 |

分页查询使用 `page`、`page_size`、`search`、`search_key`、`sort_by` 和 `sort_order`。页码从 1 开始，每页 1 至 1000 条。升序传 1，降序传 -1。分页结果包含 `items`、`total`、`page`、`page_size`、`total_pages`。分类等小列表返回数组。金额响应使用十进制字符串。

## 零售交易

| 方法与路径 | 行为 |
| --- | --- |
| `GET /retail/catalog?q=...` | 按条码、名称、SKU、编号或分类查找可售规格，最多 48 项，可传 `unit_id` 精确定位。需 `products:read` |
| `POST /sales` | 服务端核价、校验实收、保存成交快照并扣库存。返回销售记录、`total`、`received`、`change_due` |
| `GET /sales?q=...&before=...` | 查询单号、客户或收银员，按 ID 倒序，每次最多 50 条。下一页传最后一条 ID。需 `sales:read` |
| `GET /sales/summary?from=...&until=...` | 传带时区的时间戳，按左闭右开区间汇总笔数、原销售额、退款额、现金与银行卡净额。需 `sales:read` |
| `POST /sales/{id}/refund` | 输入 `{"reason":"原包装退回"}`，整单回库并记录退货人，重复请求返回 409。需 `sales:read` 和 `sales:refund` |

```json
{"request_id":"57d31874-d85c-4417-a3cb-a0dc0fc6d78e","payment":"cash","received":"150.00","lines":[{"product_unit_id":3,"quantity":2,"expected_price":"72.00"}]}
```

收款要求 `sales:create`、`sales:read`、`pricing:calculate`、`products:read`。可选 `customer_id` 另需 `customers:read`。可选 `draft_id` 需要 `orders:read`、`orders:delete`，结算和删除原挂单在同一事务提交。每单 1 至 50 个不同规格。`cash` 支持找零，`card` 要求实收等于应收。银行卡资金操作在外部完成。

每笔收银分配全新 UUID。响应丢失时同一操作员原样重发，返回已成交结果。相同 UUID 改内容或操作者、价格变化或挂单已处理都返回 409。已入账的销售库存流水禁止直接修改和删除。退货按原包装换算和原出库成本入库。

列表中的 `print_status` 指当前销售或退货凭证的最近打印尝试。`null` 表示未登记，`sending` 表示已登记但未收到结果，`submitted` 表示已提交，`unconfirmed` 表示结果未确认。打印命令和设备配置仅供 [Tauri IPC](../docs/PRINTING.md) 使用。

## 报价到草稿

`POST /pricing/calculate` 和 `POST /pricing/calculate-detailed` 接受商品单位主键、正整数数量及可选客户主键。所有核价请求均需 `pricing:calculate` 和 `products:read`，指定客户另需 `customers:read`。批量接口 `POST /pricing/calculate-batch` 使用下列结构，限制为 1 至 500 行，按输入顺序返回。

```json
{"customer_id": 1, "items": [{"product_unit_id": 3, "quantity": 2}]}
```

保存草稿时将每行返回的 `final_price` 原样传作 `expected_price`。草稿限 1 至 50 个不同规格。下面为字段示例，实际金额取核价响应。

```json
{"customer_id": 1, "lines": [{"product_unit_id": 3, "quantity": 2, "expected_price": "72.00"}]}
```

服务用同一数据库快照复核整单并保存名称、数量及成交单价。报价变化时返回 409，客户端应重新核价并由操作员确认。草稿不占用库存。需要 `orders:create`、`products:read`、`pricing:calculate`，指定客户时另需 `customers:read`。

## 入库与出库

```json
{"product_id": 1, "product_unit_id": 3, "record_type": "IN", "quantity": 2, "unit_price": "48.75", "note": "到货"}
```

这里的 `product_id` 引用商品内部主键。数量与单价按所选包装计，省略规格表示基础单位。举例说，若每箱 24 罐，上述流水增加 48 罐，总额为 97.50。出库传 `OUT`。总额和基础数量由服务生成。客户端提交 `total_price` 会被拒绝。换算后的基础数量必须是整数。

更正可修改方向、数量、单价与备注。每笔流水保存当时的单位、换算率、前置库存和成本。新增时锁住商品行，更正和删除从原始快照起按流水顺序重算。任何中间余额为负都会回滚。
