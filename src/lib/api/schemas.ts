/**
 * Zod schemas for runtime type validation
 * Ensures frontend types match backend DTOs
 */
import { z } from "zod";

// ===== Common Schemas =====

/**
 * Decimal type from Rust backend (serialized as string "99.99")
 * Allows any number of decimal places
 */
export const DecimalSchema = z.string().regex(/^\d+(\.\d+)?$/, {
	message: "Invalid decimal format",
});

/**
 * Extended Decimal type for values with more precision (up to 4 decimal places)
 * Used for conversion factors and multipliers
 */
export const ExtendedDecimalSchema = z.string().regex(/^\d+(\.\d{1,4})?$/, {
	message: "Invalid decimal format",
});

/**
 * Signed Extended Decimal type (supports negative numbers)
 * Used for pricing modifiers (can be positive for surcharge or negative for discount)
 */
export const SignedExtendedDecimalSchema = z.string().regex(/^-?\d+(\.\d{1,4})?$/, {
	message: "Invalid decimal format",
});

/**
 * ISO 8601 datetime string from PostgreSQL TIMESTAMPTZ
 * Accepts standard ISO format or allows offset based on Zod's strictness
 */
export const DateTimeSchema = z.string();

/**
 * Generic paginated response wrapper
 */
export function createPaginatedSchema<T extends z.ZodTypeAny>(itemSchema: T) {
	return z.object({
		items: z.array(itemSchema),
		total: z.number().int().nonnegative(),
		page: z.number().int().positive(),
		page_size: z.number().int().nonnegative(),
		total_pages: z.number().int().nonnegative(),
	});
}

// ===== Auth Schemas =====

export const UserInfoSchema = z.object({
	id: z.number().int().positive(),
	username: z.string().min(1),
	permissions: z.array(z.string()),
});

export type UserInfo = z.infer<typeof UserInfoSchema>;

export const LoginResponseSchema = z.object({
	token: z.string().min(1),
	user: UserInfoSchema,
	expires_at: z.number().int().positive(),
});

export type LoginResponse = z.infer<typeof LoginResponseSchema>;

// ===== Product Schemas =====

export const ProductSchema = z.object({
	id: z.number().int().positive(),
	supplier_id: z.number().int().positive(),
	category_id: z.number().int().positive(),
	name: z.string().min(1).max(255),
	sku: z.string().min(1).max(50),
	product_id: z.number().int().positive(),
	barcode: z.union([z.string().max(100), z.null()]).optional(),
	description: z.union([z.string(), z.null()]).optional(),
	tax_rate: z.number().int().min(0).max(100),
	price: DecimalSchema,
	stock_quantity: z.number().int().nonnegative(),
	sub_category: z.union([z.string().max(100), z.null()]).optional(),
	base_unit: z.string().min(1).max(20),
	name_es: z.union([z.string().max(255), z.null()]).optional(),
	cost_price: DecimalSchema,
	is_active: z.boolean(),
	created_at: DateTimeSchema,
	updated_at: DateTimeSchema,
});

export type Product = z.infer<typeof ProductSchema>;

export const CreateProductRequestSchema = z.object({
	supplier_id: z.number().int().positive(),
	category_id: z.number().int().positive(),
	name: z.string().min(1).max(255),
	sku: z.string().min(1).max(50),
	product_id: z.number().int().positive(),
	barcode: z.union([z.string().max(100), z.literal("")]).optional(),
	description: z.union([z.string(), z.literal("")]).optional(),
	tax_rate: z.number().int().min(0).max(100),
	price: z.number().nonnegative(), // Frontend sends number, backend converts to Decimal
	stock_quantity: z.number().int().nonnegative(),
	sub_category: z.union([z.string().max(100), z.literal("")]).optional(),
	base_unit: z.string().min(1).max(20),
	name_es: z.union([z.string().max(255), z.literal("")]).optional(),
	cost_price: z.number().nonnegative().optional().default(0),
});

export type CreateProductRequest = z.infer<typeof CreateProductRequestSchema>;

export const UpdateProductRequestSchema = z.object({
	supplier_id: z.number().int().positive().optional(),
	category_id: z.number().int().positive().optional(),
	name: z.string().min(1).max(255).optional(),
	sku: z.string().min(1).max(50).optional(),
	product_id: z.number().int().positive().optional(),
	barcode: z.union([z.string().max(100), z.literal("")]).optional(),
	description: z.union([z.string(), z.literal("")]).optional(),
	tax_rate: z.number().int().min(0).max(100).optional(),
	price: z.number().nonnegative().optional(),
	cost_price: z.number().nonnegative().optional(),
	stock_quantity: z.number().int().nonnegative().optional(),
	sub_category: z.union([z.string().max(100), z.literal("")]).optional(),
	base_unit: z.string().min(1).max(20).optional(),
});

export type UpdateProductRequest = z.infer<typeof UpdateProductRequestSchema>;

export const PaginatedProductSchema = createPaginatedSchema(ProductSchema);
export type PaginatedProductResponse = z.infer<typeof PaginatedProductSchema>;

// Product with relations (includes supplier_name and category_name)
export const ProductWithRelationsSchema = ProductSchema.extend({
	supplier_name: z.string(),
	category_name: z.string(),
});

export type ProductWithRelations = z.infer<typeof ProductWithRelationsSchema>;

export const PaginatedProductWithRelationsSchema = createPaginatedSchema(
	ProductWithRelationsSchema,
);
export type PaginatedProductWithRelationsResponse = z.infer<
	typeof PaginatedProductWithRelationsSchema
>;

// ===== Product Unit Schemas =====

export const TierPriceSchema = z.object({
	id: z.number().int().positive(),
	product_unit_id: z.number().int().positive(),
	min_quantity: z.number().int().positive(),
	price: DecimalSchema,
	is_active: z.boolean(),
	created_at: DateTimeSchema,
	updated_at: DateTimeSchema,
});

export type TierPrice = z.infer<typeof TierPriceSchema>;

export const CreateTierPriceRequestSchema = z.object({
	product_unit_id: z.number().int().positive(),
	min_quantity: z.number().int().positive({ message: "最小数量必须大于0" }),
	price: z.number().nonnegative({ message: "价格不能为负数" }),
});

export type CreateTierPriceRequest = z.infer<typeof CreateTierPriceRequestSchema>;

export const TierPriceInputSchema = z.object({
	min_quantity: z.number().int().positive({ message: "最小数量必须大于0" }),
	price: z.number().nonnegative({ message: "价格不能为负数" }),
});

export type TierPriceInput = z.infer<typeof TierPriceInputSchema>;

export const ProductUnitSchema = z.object({
	id: z.number().int().positive(),
	product_id: z.number().int().positive(),
	unit_name: z.string().min(1).max(20),
	barcode: z.union([z.string().max(100), z.null()]).optional(),
	conversion_factor: ExtendedDecimalSchema,
	level: z.number().int().nonnegative(),
	description: z.union([z.string().max(100), z.null()]).optional(),
	price_multiplier: ExtendedDecimalSchema,
	is_purchasable: z.boolean(),
	is_salable: z.boolean(),
	is_default: z.boolean(),
	is_active: z.boolean(),
	created_at: z.string(),
	updated_at: z.string(),
	tier_prices: z.array(TierPriceSchema).nullable().optional(),
});

export type ProductUnit = z.infer<typeof ProductUnitSchema>;

export const CreateProductUnitRequestSchema = z.object({
	product_id: z.number().int().positive(),
	unit_name: z.string().min(1).max(20),
	barcode: z.union([z.string().max(100), z.literal("")]).optional(),
	conversion_factor: z.number().positive(),
	level: z.number().int().nonnegative(),
	description: z.union([z.string().max(100), z.literal("")]).optional(),
	price_multiplier: z.number().positive().optional(),
	is_purchasable: z.boolean().optional(),
	is_salable: z.boolean().optional(),
	is_default: z.boolean().optional(),
	tier_prices: z.array(TierPriceInputSchema).optional(),
});

export type CreateProductUnitRequest = z.infer<typeof CreateProductUnitRequestSchema>;

export const UpdateProductUnitRequestSchema = z.object({
	unit_name: z.string().min(1).max(20).optional(),
	barcode: z.union([z.string().max(100), z.literal("")]).optional(),
	conversion_factor: z.number().positive().optional(),
	level: z.number().int().nonnegative().optional(),
	description: z.union([z.string().max(100), z.literal("")]).optional(),
	price_multiplier: z.number().positive().optional(),
	is_purchasable: z.boolean().optional(),
	is_salable: z.boolean().optional(),
	is_default: z.boolean().optional(),
	is_active: z.boolean().optional(),
	tier_prices: z.array(TierPriceInputSchema).optional(),
});

export type UpdateProductUnitRequest = z.infer<typeof UpdateProductUnitRequestSchema>;

// ===== Supplier Schemas =====

export const SupplierSchema = z.object({
	id: z.number().int().positive(),
	name: z.string().min(1).max(255),
	contact_person: z.string().max(255).nullable().optional(),
	phone: z.string().max(50).nullable().optional(),
	email: z.union([z.string().email().max(255), z.literal(""), z.null()]).optional(),
	address: z.string().nullable().optional(),
	nif: z.string().max(50).nullable().optional(),
	postal_code: z.string().max(20).nullable().optional(),
	city: z.string().max(100).nullable().optional(),
	province: z.string().max(100).nullable().optional(),
	country: z.string().max(100).nullable().optional(),
	is_active: z.boolean(),
	created_at: DateTimeSchema,
	updated_at: DateTimeSchema,
});

export type Supplier = z.infer<typeof SupplierSchema>;

export const CreateSupplierRequestSchema = z.object({
	name: z.string().min(1).max(255),
	contact_person: z.string().max(255).optional(),
	phone: z.string().max(50).optional(),
	email: z.union([z.string().email().max(255), z.literal("")]).optional(),
	address: z.string().optional(),
	nif: z.string().max(50).optional(),
	postal_code: z.string().max(20).optional(),
	city: z.string().max(100).optional(),
	province: z.string().max(100).optional(),
	country: z.string().max(100).optional(),
});

export type CreateSupplierRequest = z.infer<typeof CreateSupplierRequestSchema>;

export const UpdateSupplierRequestSchema = CreateSupplierRequestSchema.partial();
export type UpdateSupplierRequest = z.infer<typeof UpdateSupplierRequestSchema>;

export const PaginatedSupplierSchema = createPaginatedSchema(SupplierSchema);
export type PaginatedSupplierResponse = z.infer<typeof PaginatedSupplierSchema>;

// ===== Customer Schemas =====

export const CustomerSchema = z.object({
	id: z.number().int().positive(),
	name: z.string().min(1).max(255),
	contact_person: z.string().max(255).nullable().optional(),
	phone: z.string().max(50).nullable().optional(),
	email: z.union([z.string().email().max(255), z.literal(""), z.null()]).optional(),
	address: z.string().nullable().optional(),
	nif: z.string().max(50).nullable().optional(),
	postal_code: z.string().max(20).nullable().optional(),
	city: z.string().max(100).nullable().optional(),
	province: z.string().max(100).nullable().optional(),
	country: z.string().max(100).nullable().optional(),
	customer_group_id: z.union([z.number().int().positive(), z.null()]).optional(),
	is_active: z.boolean(),
	created_at: DateTimeSchema,
	updated_at: DateTimeSchema,
});

export type Customer = z.infer<typeof CustomerSchema>;

export const CreateCustomerRequestSchema = z.object({
	name: z.string().min(1).max(255),
	contact_person: z.string().max(255).optional(),
	phone: z.string().max(50).optional(),
	email: z.union([z.string().email().max(255), z.literal("")]).optional(),
	address: z.string().optional(),
	nif: z.string().max(50).optional(),
	postal_code: z.string().max(20).optional(),
	city: z.string().max(100).optional(),
	province: z.string().max(100).optional(),
	country: z.string().max(100).optional(),
	customer_group_id: z.union([z.number().int().positive(), z.null()]).optional(),
});

export type CreateCustomerRequest = z.infer<typeof CreateCustomerRequestSchema>;

export const UpdateCustomerRequestSchema = CreateCustomerRequestSchema.partial().extend({
	is_active: z.boolean().optional(),
});
export type UpdateCustomerRequest = z.infer<typeof UpdateCustomerRequestSchema>;

export const PaginatedCustomerSchema = createPaginatedSchema(CustomerSchema);
export type PaginatedCustomerResponse = z.infer<typeof PaginatedCustomerSchema>;

// ===== Category Schemas =====

export const CategorySchema = z.object({
	id: z.number().int().positive(),
	name: z.string().min(1).max(100),
	description: z.union([z.string(), z.null()]).optional(),
	is_active: z.boolean(),
	created_at: DateTimeSchema,
	updated_at: DateTimeSchema,
});

export type Category = z.infer<typeof CategorySchema>;

export const CreateCategoryRequestSchema = z.object({
	name: z.string().min(1).max(100),
	description: z.union([z.string(), z.literal("")]).optional(),
});

export type CreateCategoryRequest = z.infer<typeof CreateCategoryRequestSchema>;

export const UpdateCategoryRequestSchema = z.object({
	name: z.string().min(1).max(100).optional(),
	description: z.union([z.string(), z.literal("")]).optional(),
	is_active: z.boolean().optional(),
});

export type UpdateCategoryRequest = z.infer<typeof UpdateCategoryRequestSchema>;

// ===== Inventory Record Schemas =====

export const InventoryRecordSchema = z.object({
	sale_id: z.int().nullable(),
	id: z.number().int().positive(),
	product_id: z.number().int().positive(),
	product_unit_id: z.number().int().positive().nullable().optional(),
	record_type: z.enum(["IN", "OUT"]),
	quantity: z.number().int().positive(),
	unit_price: DecimalSchema,
	total_price: DecimalSchema,
	note: z.union([z.string(), z.null()]).optional(),
	product_name: z.string().nullish(),
	unit_name: z.string(),
	base_quantity: z.number().int().positive(),
	product_sku: z.string().nullish(),
	created_at: DateTimeSchema,
});

export type InventoryRecord = z.infer<typeof InventoryRecordSchema>;

export const CreateInventoryRecordRequestSchema = z.object({
	product_id: z.number().int().positive(),
	product_unit_id: z.number().int().positive().nullable().optional(),
	record_type: z.enum(["IN", "OUT"]),
	quantity: z.number().int().positive(),
	unit_price: z.number().nonnegative(),
	note: z.union([z.string(), z.literal("")]).optional(),
});

export type CreateInventoryRecordRequest = z.infer<typeof CreateInventoryRecordRequestSchema>;

export const UpdateInventoryRecordRequestSchema = z.object({
	record_type: z.enum(["IN", "OUT"]).optional(),
	quantity: z.number().int().positive().optional(),
	unit_price: z.number().nonnegative().optional(),
	note: z.union([z.string(), z.literal("")]).optional(),
});

export type UpdateInventoryRecordRequest = z.infer<typeof UpdateInventoryRecordRequestSchema>;

export const PaginatedInventoryRecordSchema = createPaginatedSchema(InventoryRecordSchema);
export type PaginatedInventoryRecordResponse = z.infer<typeof PaginatedInventoryRecordSchema>;

// ===== Generic Response Type =====

export const PaginatedResponseSchema = <T extends z.ZodTypeAny>(itemSchema: T) =>
	createPaginatedSchema(itemSchema);

// ===== User Schemas =====

export const UserSchema = z.object({
	id: z.number().int().positive(),
	username: z.string().min(1),
	permissions: z.array(z.string()),
	created_at: DateTimeSchema,
	updated_at: DateTimeSchema,
});

export type User = z.infer<typeof UserSchema>;

export const NewPasswordSchema = z.string().refine((value) => {
	const length = new TextEncoder().encode(value).length;
	return length >= 12 && length <= 72;
}, "密码长度应为 12 至 72 字节");
export const CreateUserRequestSchema = z.object({
	username: z.string().min(1).max(100),
	password: NewPasswordSchema,
	permissions: z.array(z.string()).optional(),
});

export type CreateUserRequest = z.infer<typeof CreateUserRequestSchema>;

export const UpdateUserRequestSchema = z.object({
	password: NewPasswordSchema.optional(),
	permissions: z.array(z.string()).optional(),
});

export type UpdateUserRequest = z.infer<typeof UpdateUserRequestSchema>;

export const PaginatedUserSchema = createPaginatedSchema(UserSchema);
export type PaginatedUserResponse = z.infer<typeof PaginatedUserSchema>;

// ===== Tags Schemas =====

export const TagSchema = z.object({
	id: z.number().int().positive(),
	name: z.string().min(1).max(50),
	color: z.string().regex(/^#[0-9A-Fa-f]{6}$/, "颜色必须是十六进制格式 #RRGGBB"),
	is_system: z.boolean(),
	is_active: z.boolean(),
	created_at: DateTimeSchema,
	updated_at: DateTimeSchema,
});

export type Tag = z.infer<typeof TagSchema>;

export const TagWithUsageSchema = TagSchema.extend({
	usage_count: z.number().int().nonnegative(),
});

export type TagWithUsage = z.infer<typeof TagWithUsageSchema>;

export const CreateTagRequestSchema = z.object({
	name: z.string().min(1, "标签名称不能为空").max(50, "标签名称过长"),
	color: z.string().regex(/^#[0-9A-Fa-f]{6}$/, "颜色必须是十六进制格式 #RRGGBB"),
});

export type CreateTagRequest = z.infer<typeof CreateTagRequestSchema>;

export const UpdateTagRequestSchema = z.object({
	name: z.string().min(1).max(50).optional(),
	color: z
		.string()
		.regex(/^#[0-9A-Fa-f]{6}$/)
		.optional(),
	is_active: z.boolean().optional(),
});

export type UpdateTagRequest = z.infer<typeof UpdateTagRequestSchema>;

// ===== Pricing System Schemas =====

// Enums
export const TargetTypeSchema = z.enum(["GROUP", "CUSTOMER"]);
export type TargetType = z.infer<typeof TargetTypeSchema>;

export const ScopeSchema = z.enum(["GLOBAL", "CATEGORY", "TAG", "PRODUCT"]);
export type Scope = z.infer<typeof ScopeSchema>;

export const ModifierTypeSchema = z.enum(["PERCENTAGE", "FIXED_AMOUNT"]);
export type ModifierType = z.infer<typeof ModifierTypeSchema>;

// Customer Groups
export const CustomerGroupSchema = z.object({
	id: z.number().int().positive(),
	name: z.string().min(1).max(100),
	description: z.union([z.string(), z.null()]).optional(),
	parent_group_id: z.union([z.number().int().positive(), z.null()]).optional(),
	color: z.union([z.string().max(50), z.null()]).optional(),
	is_active: z.boolean(),
	created_at: DateTimeSchema,
	updated_at: DateTimeSchema,
});

export type CustomerGroup = z.infer<typeof CustomerGroupSchema>;

export const CreateCustomerGroupRequestSchema = z.object({
	name: z.string().min(1, "客户组名称不能为空").max(100, "客户组名称过长"),
	description: z.union([z.string(), z.literal("")]).optional(),
	parent_group_id: z.number().int().positive().optional(),
	color: z.union([z.string().max(50), z.literal("")]).optional(),
});

export type CreateCustomerGroupRequest = z.infer<typeof CreateCustomerGroupRequestSchema>;

export const UpdateCustomerGroupRequestSchema = z.object({
	name: z.string().min(1).max(100).optional(),
	description: z.union([z.string(), z.literal("")]).optional(),
	parent_group_id: z.union([z.number().int().positive(), z.null()]).optional(),
	color: z.union([z.string().max(50), z.literal("")]).optional(),
	is_active: z.boolean().optional(),
});

export type UpdateCustomerGroupRequest = z.infer<typeof UpdateCustomerGroupRequestSchema>;

// Tier Prices
// Moved up to be used in ProductUnitSchema
// export const TierPriceSchema = z.object({ ... });
// export type TierPrice = z.infer<typeof TierPriceSchema>;
// export const CreateTierPriceRequestSchema = z.object({ ... });
// export type CreateTierPriceRequest = z.infer<typeof CreateTierPriceRequestSchema>;

export const UpdateTierPriceRequestSchema = z.object({
	min_quantity: z.number().int().positive().optional(),
	price: z.number().nonnegative().optional(),
	is_active: z.boolean().optional(),
});

export type UpdateTierPriceRequest = z.infer<typeof UpdateTierPriceRequestSchema>;

// TierPriceInputSchema moved up

export const BatchCreateTierPricesRequestSchema = z.object({
	product_unit_id: z.number().int().positive(),
	tiers: z.array(TierPriceInputSchema).min(1, "至少需要一个阶梯价格"),
});

export type BatchCreateTierPricesRequest = z.infer<typeof BatchCreateTierPricesRequestSchema>;

// Pricing Rules
export const PricingRuleSchema = z.object({
	id: z.number().int().positive(),
	name: z.string().min(1).max(255),
	description: z.union([z.string(), z.null()]).optional(),
	target_type: TargetTypeSchema,
	target_id: z.number().int().positive(),
	scope: ScopeSchema,
	scope_id: z.union([z.number().int().positive(), z.null()]).optional(),
	modifier_type: ModifierTypeSchema,
	modifier_value: SignedExtendedDecimalSchema,
	valid_from: z.union([DateTimeSchema, z.null()]).optional(),
	valid_until: z.union([DateTimeSchema, z.null()]).optional(),
	priority: z.number().int().min(1).max(9),
	is_active: z.boolean(),
	created_at: DateTimeSchema,
	updated_at: DateTimeSchema,
});

export type PricingRule = z.infer<typeof PricingRuleSchema>;

export const CreatePricingRuleRequestSchema = z.object({
	name: z.string().min(1, "规则名称不能为空").max(255, "规则名称过长"),
	description: z.union([z.string(), z.literal("")]).optional(),
	target_type: TargetTypeSchema,
	target_id: z.number().int().positive(),
	scope: ScopeSchema,
	scope_id: z.union([z.number().int().positive(), z.null()]).optional(),
	modifier_type: ModifierTypeSchema,
	modifier_value: z.number(),
	valid_from: z.union([z.string().datetime(), z.literal("")]).optional(),
	valid_until: z.union([z.string().datetime(), z.literal("")]).optional(),
});

export type CreatePricingRuleRequest = z.infer<typeof CreatePricingRuleRequestSchema>;

export const UpdatePricingRuleRequestSchema = z.object({
	name: z.string().min(1).max(255).optional(),
	description: z.union([z.string(), z.literal("")]).optional(),
	target_type: TargetTypeSchema.optional(),
	target_id: z.number().int().positive().optional(),
	scope: ScopeSchema.optional(),
	scope_id: z.union([z.number().int().positive(), z.null()]).optional(),
	modifier_type: ModifierTypeSchema.optional(),
	modifier_value: z.number().optional(),
	valid_from: z.union([z.string().datetime(), z.literal(""), z.null()]).optional(),
	valid_until: z.union([z.string().datetime(), z.literal(""), z.null()]).optional(),
	is_active: z.boolean().optional(),
});

export type UpdatePricingRuleRequest = z.infer<typeof UpdatePricingRuleRequestSchema>;

// Price Calculation
export const PricingRuleInfoSchema = z.object({
	id: z.number().int().positive(),
	name: z.string(),
	priority: z.number().int().min(1).max(9),
	modifier_type: ModifierTypeSchema,
	modifier_value: SignedExtendedDecimalSchema,
});

export type PricingRuleInfo = z.infer<typeof PricingRuleInfoSchema>;

export const DetailedPricingRuleInfoSchema = z.object({
	id: z.number().int().positive(),
	name: z.string(),
	description: z.union([z.string(), z.null()]).optional(),
	priority: z.number().int().min(1).max(9),
	target_type: TargetTypeSchema,
	target_id: z.number().int().positive(),
	scope: ScopeSchema,
	scope_id: z.union([z.number().int().positive(), z.null()]).optional(),
	modifier_type: ModifierTypeSchema,
	modifier_value: SignedExtendedDecimalSchema,
	is_applied: z.boolean(),
	result_price: z.union([DecimalSchema, z.null()]).optional(),
});

export type DetailedPricingRuleInfo = z.infer<typeof DetailedPricingRuleInfoSchema>;

export const PriceCalculationResponseSchema = z.object({
	final_price: DecimalSchema,
	base_price: DecimalSchema,
	tier_price: z.union([DecimalSchema, z.null()]).optional(),
	applied_rule: z.union([PricingRuleInfoSchema, z.null()]).optional(),
});

export type PriceCalculationResponse = z.infer<typeof PriceCalculationResponseSchema>;

export const DetailedPriceCalculationResponseSchema = z.object({
	final_price: DecimalSchema,
	base_price: DecimalSchema,
	tier_price: z.union([DecimalSchema, z.null()]).optional(),
	all_matched_rules: z.array(DetailedPricingRuleInfoSchema),
	applied_rule: z.union([PricingRuleInfoSchema, z.null()]).optional(),
	overridden_count: z.number().int().nonnegative(),
	calculation_steps: z.array(z.string()),
});

export type DetailedPriceCalculationResponse = z.infer<
	typeof DetailedPriceCalculationResponseSchema
>;

export const CalculatePriceRequestSchema = z.object({
	product_unit_id: z.number().int().positive(),
	quantity: z.number().int().positive({ message: "数量必须大于0" }),
	customer_id: z.number().int().positive().optional(),
});

export type CalculatePriceRequest = z.infer<typeof CalculatePriceRequestSchema>;

export const CartItemSchema = z.object({
	product_unit_id: z.number().int().positive(),
	quantity: z.number().int().positive(),
});

export type CartItem = z.infer<typeof CartItemSchema>;

export const BatchCalculatePriceRequestSchema = z.object({
	items: z.array(CartItemSchema).min(1, "至少需要一个商品"),
	customer_id: z.number().int().positive().optional(),
});

export type BatchCalculatePriceRequest = z.infer<typeof BatchCalculatePriceRequestSchema>;

export const BatchPriceCalculationResponseSchema = z.object({
	items: z.array(PriceCalculationResponseSchema),
});

export type BatchPriceCalculationResponse = z.infer<typeof BatchPriceCalculationResponseSchema>;
