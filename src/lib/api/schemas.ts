/**
 * Zod schemas for runtime type validation
 * Ensures frontend types match backend DTOs
 */
import { z } from 'zod';

// ===== Common Schemas =====

/**
 * Decimal type from Rust backend (serialized as string "99.99")
 * Allows up to 2 decimal places
 */
export const DecimalSchema = z.string().regex(/^\d+(\.\d{1,2})?$/, {
	message: 'Invalid decimal format',
});

/**
 * Extended Decimal type for values with more precision (up to 4 decimal places)
 * Used for conversion factors and multipliers
 */
export const ExtendedDecimalSchema = z.string().regex(/^\d+(\.\d{1,4})?$/, {
	message: 'Invalid decimal format',
});

/**
 * ISO 8601 datetime string from PostgreSQL TIMESTAMPTZ
 */
export const DateTimeSchema = z.string().datetime();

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
	product_id: z.number().int().positive().nullable().optional(),
	barcode: z.string().max(100).nullable().optional(),
	description: z.string().nullable().optional(),
	tax_rate: z.number().int().min(0).max(100),
	price: DecimalSchema,
	stock_quantity: z.number().int().nonnegative(),
	sub_category: z.string().max(100).nullable().optional(),
	base_unit: z.string().min(1).max(20),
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
	product_id: z.number().int().positive().optional(),
	barcode: z.string().max(100).optional(),
	description: z.string().optional(),
	tax_rate: z.number().int().min(0).max(100),
	price: z.number().nonnegative(), // Frontend sends number, backend converts to Decimal
	stock_quantity: z.number().int().nonnegative(),
	sub_category: z.string().max(100).optional(),
	base_unit: z.string().min(1).max(20),
});

export type CreateProductRequest = z.infer<typeof CreateProductRequestSchema>;

export const UpdateProductRequestSchema = z.object({
	supplier_id: z.number().int().positive().optional(),
	category_id: z.number().int().positive().optional(),
	name: z.string().min(1).max(255).optional(),
	sku: z.string().min(1).max(50).optional(),
	product_id: z.number().int().positive().optional(),
	barcode: z.string().max(100).optional(),
	description: z.string().optional(),
	tax_rate: z.number().int().min(0).max(100).optional(),
	price: z.number().nonnegative().optional(),
	stock_quantity: z.number().int().nonnegative().optional(),
	sub_category: z.string().max(100).optional(),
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
	ProductWithRelationsSchema
);
export type PaginatedProductWithRelationsResponse = z.infer<
	typeof PaginatedProductWithRelationsSchema
>;

// ===== Product Unit Schemas =====

export const ProductUnitSchema = z.object({
	id: z.number().int().positive(),
	product_id: z.number().int().positive(),
	unit_name: z.string().min(1).max(20),
	barcode: z.string().max(100).nullable().optional(),
	conversion_factor: ExtendedDecimalSchema,
	level: z.number().int().nonnegative(),
	description: z.string().max(100).nullable().optional(),
	price_multiplier: ExtendedDecimalSchema,
	is_purchasable: z.boolean(),
	is_salable: z.boolean(),
	is_default: z.boolean(),
	is_active: z.boolean(),
	created_at: z.string(),
	updated_at: z.string(),
});

export type ProductUnit = z.infer<typeof ProductUnitSchema>;

export const CreateProductUnitRequestSchema = z.object({
	product_id: z.number().int().positive(),
	unit_name: z.string().min(1).max(20),
	barcode: z.string().max(100).optional(),
	conversion_factor: z.number().positive(),
	level: z.number().int().nonnegative(),
	description: z.string().max(100).optional(),
	price_multiplier: z.number().positive().optional(),
	is_purchasable: z.boolean().optional(),
	is_salable: z.boolean().optional(),
	is_default: z.boolean().optional(),
});

export type CreateProductUnitRequest = z.infer<typeof CreateProductUnitRequestSchema>;

export const UpdateProductUnitRequestSchema = z.object({
	unit_name: z.string().min(1).max(20).optional(),
	barcode: z.string().max(100).optional(),
	conversion_factor: z.number().positive().optional(),
	level: z.number().int().nonnegative().optional(),
	description: z.string().max(100).optional(),
	price_multiplier: z.number().positive().optional(),
	is_purchasable: z.boolean().optional(),
	is_salable: z.boolean().optional(),
	is_default: z.boolean().optional(),
	is_active: z.boolean().optional(),
});

export type UpdateProductUnitRequest = z.infer<typeof UpdateProductUnitRequestSchema>;

// ===== Supplier Schemas =====

export const SupplierSchema = z.object({
	id: z.number().int().positive(),
	name: z.string().min(1).max(255),
	contact_person: z.string().max(255).nullable().optional(),
	phone: z.string().max(50).nullable().optional(),
	email: z.string().email().max(255).nullable().optional(),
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
	email: z.string().email().max(255).optional(),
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
	email: z.string().email().max(255).nullable().optional(),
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

export type Customer = z.infer<typeof CustomerSchema>;

export const CreateCustomerRequestSchema = z.object({
	name: z.string().min(1).max(255),
	contact_person: z.string().max(255).optional(),
	phone: z.string().max(50).optional(),
	email: z.string().email().max(255).optional(),
	address: z.string().optional(),
	nif: z.string().max(50).optional(),
	postal_code: z.string().max(20).optional(),
	city: z.string().max(100).optional(),
	province: z.string().max(100).optional(),
	country: z.string().max(100).optional(),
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
	description: z.string().nullable().optional(),
	is_active: z.boolean(),
	created_at: DateTimeSchema,
	updated_at: DateTimeSchema,
});

export type Category = z.infer<typeof CategorySchema>;

export const CreateCategoryRequestSchema = z.object({
	name: z.string().min(1).max(100),
	description: z.string().optional(),
});

export type CreateCategoryRequest = z.infer<typeof CreateCategoryRequestSchema>;

export const UpdateCategoryRequestSchema = z.object({
	name: z.string().min(1).max(100).optional(),
	description: z.string().optional(),
	is_active: z.boolean().optional(),
});

export type UpdateCategoryRequest = z.infer<typeof UpdateCategoryRequestSchema>;

// ===== Inventory Record Schemas =====

export const InventoryRecordSchema = z.object({
	id: z.number().int().positive(),
	product_id: z.number().int().positive(),
	record_type: z.enum(['IN', 'OUT']),
	quantity: z.number().int().positive(),
	unit_price: DecimalSchema,
	total_price: DecimalSchema,
	note: z.string().nullable().optional(),
});

export type InventoryRecord = z.infer<typeof InventoryRecordSchema>;

export const CreateInventoryRecordRequestSchema = z.object({
	product_id: z.number().int().positive(),
	record_type: z.enum(['IN', 'OUT']),
	quantity: z.number().int().positive(),
	unit_price: z.number().nonnegative(),
	total_price: z.number().nonnegative(),
	note: z.string().optional(),
});

export type CreateInventoryRecordRequest = z.infer<typeof CreateInventoryRecordRequestSchema>;

export const UpdateInventoryRecordRequestSchema = z.object({
	record_type: z.enum(['IN', 'OUT']).optional(),
	quantity: z.number().int().positive().optional(),
	unit_price: z.number().nonnegative().optional(),
	total_price: z.number().nonnegative().optional(),
	note: z.string().optional(),
});

export type UpdateInventoryRecordRequest = z.infer<typeof UpdateInventoryRecordRequestSchema>;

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

export const CreateUserRequestSchema = z.object({
	username: z.string().min(1).max(100),
	password: z.string().min(6),
	permissions: z.array(z.string()).optional(),
});

export type CreateUserRequest = z.infer<typeof CreateUserRequestSchema>;

export const UpdateUserRequestSchema = z.object({
	password: z.string().min(6).optional(),
	permissions: z.array(z.string()).optional(),
});

export type UpdateUserRequest = z.infer<typeof UpdateUserRequestSchema>;

export const PaginatedUserSchema = createPaginatedSchema(UserSchema);
export type PaginatedUserResponse = z.infer<typeof PaginatedUserSchema>;
