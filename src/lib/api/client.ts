// API Client for communicating with the backend

import {
	TagSchema,
	TagWithUsageSchema,
	type Tag,
	type TagWithUsage,
	type CreateTagRequest,
	type UpdateTagRequest,
} from "./schemas";

// Re-export tag types for convenience
export type { Tag, TagWithUsage, CreateTagRequest, UpdateTagRequest };

import { invokeCommand } from "#lib/tauri/invoke.ts";

let base: Promise<string> | undefined;
export function getApiBaseUrl(): Promise<string> {
	if (!base) {
		base = (
			"__TAURI_INTERNALS__" in window
				? invokeCommand<string>("get_api_url")
				: import.meta.env.DEV || import.meta.env.MODE === "test"
					? Promise.resolve(import.meta.env.VITE_API_URL || "http://127.0.0.1:3000/api")
					: Promise.reject(new Error("请使用螃蟹零售桌面应用登录"))
		)
			.then((value: string) => value.replace(/\/+$/, ""))
			.catch((error: unknown) => {
				base = undefined;
				throw error;
			});
	}
	return base;
}

export class ApiError extends Error {
	constructor(
		message: string,
		public status = 0,
		public code?: string,
		public requestId?: string | null,
	) {
		super(message);
		this.name = "ApiError";
	}
}

export async function apiRequest<T>(endpoint: string, options: RequestInit = {}): Promise<T> {
	const baseUrl = await getApiBaseUrl();
	const session = localStorage.getItem("auth");
	const headers = new Headers(options.headers);
	headers.set("Accept", "application/json");
	if (options.body) headers.set("Content-Type", "application/json");
	if (endpoint !== "/auth/login" && session) {
		try {
			const token = JSON.parse(session)?.token;
			if (typeof token === "string") headers.set("Authorization", "Bearer " + token);
		} catch {
			/* invalid local session will be rejected by the server */
		}
	}
	const timeout = AbortSignal.timeout(30000);
	const signal = options.signal ? AbortSignal.any([options.signal, timeout]) : timeout;
	let response: Response, body: string;
	try {
		response = await fetch(baseUrl + endpoint, { ...options, signal, headers, cache: "no-store" });
		body = await response.text();
	} catch (error) {
		if (options.signal?.aborted) throw error;
		if (timeout.aborted) throw new ApiError("请求超时，请核对操作结果后再试", 0, "TIMEOUT");
		throw new ApiError("无法连接服务，请检查网络和服务地址", 0, "NETWORK_ERROR");
	}
	const requestId = response.headers.get("x-request-id");
	if (
		response.status === 401 &&
		headers.has("Authorization") &&
		session === localStorage.getItem("auth")
	) {
		window.dispatchEvent(new CustomEvent("auth:unauthorized"));
	}
	let data;
	try {
		data = body ? JSON.parse(body) : undefined;
	} catch {
		throw new ApiError("服务返回了无法识别的数据", response.status, "PARSE_ERROR", requestId);
	}
	if (!response.ok) {
		const detail = data?.error;
		let message = detail?.message || "请求失败 (" + response.status + ")";
		const permission = message.match(/Requires permission: (.+)/);
		if (permission) message = "权限不足，需要" + getReadablePermission(permission[1].trim());
		throw new ApiError(message, response.status, detail?.code, requestId);
	}
	return data;
}

export interface ListParams {
	page?: number;
	pageSize?: number;
	search?: string;
	searchKey?: string;
	sortBy?: string;
	sortOrder?: number;
}
function listQuery(params: ListParams = {}) {
	const query = new URLSearchParams();
	const fields = {
		page: params.page,
		page_size: params.pageSize,
		search: params.search,
		search_key: params.searchKey,
		sort_by: params.sortBy,
		sort_order: params.sortOrder,
	};
	for (const [key, value] of Object.entries(fields)) {
		if (value !== undefined && value !== "") query.set(key, String(value));
	}
	return query;
}
import { getReadablePermission } from "#lib/auth/permission-config.ts";

// ===== Type Imports from Schemas =====

import {
	type UserInfo,
	type LoginResponse,
	type Product,
	type ProductWithRelations,
	type CreateProductRequest,
	type UpdateProductRequest,
	type PaginatedProductWithRelationsResponse,
	type ProductUnit,
	type CreateProductUnitRequest,
	type UpdateProductUnitRequest,
	type Supplier,
	type CreateSupplierRequest,
	type UpdateSupplierRequest,
	type PaginatedSupplierResponse,
	type Customer,
	type CreateCustomerRequest,
	type UpdateCustomerRequest,
	type PaginatedCustomerResponse,
	type Category,
	type CreateCategoryRequest,
	type UpdateCategoryRequest,
	type InventoryRecord,
	type CreateInventoryRecordRequest,
	type UpdateInventoryRecordRequest,
	type User,
	type CreateUserRequest,
	type UpdateUserRequest,
	type PaginatedUserResponse,
	LoginResponseSchema,
	UserInfoSchema,
	ProductSchema,
	PaginatedProductWithRelationsSchema,
	ProductUnitSchema,
	SupplierSchema,
	PaginatedSupplierSchema,
	CustomerSchema,
	PaginatedCustomerSchema,
	CategorySchema,
	PaginatedInventoryRecordSchema,
	InventoryRecordSchema,
	UserSchema,
	PaginatedUserSchema,
	// Pricing system types
	type CustomerGroup,
	type CreateCustomerGroupRequest,
	type UpdateCustomerGroupRequest,
	type TierPrice,
	type CreateTierPriceRequest,
	type UpdateTierPriceRequest,
	type BatchCreateTierPricesRequest,
	type PricingRule,
	type CreatePricingRuleRequest,
	type UpdatePricingRuleRequest,
	type PriceCalculationResponse,
	type DetailedPriceCalculationResponse,
	type CalculatePriceRequest,
	type BatchCalculatePriceRequest,
	type BatchPriceCalculationResponse,
	type TargetType,
	type Scope,
	CustomerGroupSchema,
	TierPriceSchema,
	PricingRuleSchema,
	PriceCalculationResponseSchema,
	DetailedPriceCalculationResponseSchema,
	BatchPriceCalculationResponseSchema,
} from "./schemas";

// Re-export types for backward compatibility
export type {
	UserInfo,
	LoginResponse,
	Product,
	ProductWithRelations,
	CreateProductRequest,
	UpdateProductRequest,
	ProductUnit,
	CreateProductUnitRequest,
	UpdateProductUnitRequest,
	Supplier,
	CreateSupplierRequest,
	UpdateSupplierRequest,
	Customer,
	CreateCustomerRequest,
	UpdateCustomerRequest,
	Category,
	CreateCategoryRequest,
	UpdateCategoryRequest,
	InventoryRecord,
	CreateInventoryRecordRequest,
	UpdateInventoryRecordRequest,
	PaginatedInventoryRecordResponse,
	User,
	CreateUserRequest,
	UpdateUserRequest,
	PaginatedUserResponse,
	PaginatedCustomerResponse,
	// Pricing system
	CustomerGroup,
	CreateCustomerGroupRequest,
	UpdateCustomerGroupRequest,
	TierPrice,
	CreateTierPriceRequest,
	UpdateTierPriceRequest,
	BatchCreateTierPricesRequest,
	PricingRule,
	CreatePricingRuleRequest,
	UpdatePricingRuleRequest,
	PriceCalculationResponse,
	DetailedPriceCalculationResponse,
	CalculatePriceRequest,
	BatchCalculatePriceRequest,
	BatchPriceCalculationResponse,
	TargetType,
	Scope,
};

import { type PaginatedInventoryRecordResponse } from "./schemas";

// ===== Auth API =====

export interface LoginRequest {
	username: string;
	password: string;
}

export async function loginApi(username: string, password: string): Promise<LoginResponse> {
	const data = await apiRequest<LoginResponse>("/auth/login", {
		method: "POST",
		body: JSON.stringify({ username, password }),
	});
	// Runtime validation
	return LoginResponseSchema.parse(data);
}

export async function logoutApi(): Promise<void> {
	return apiRequest<void>("/auth/logout", {
		method: "POST",
		body: JSON.stringify({}),
	});
}

export async function getMeApi(): Promise<UserInfo> {
	const data = await apiRequest<UserInfo>("/auth/me");
	// Runtime validation
	return UserInfoSchema.parse(data);
}

// ===== Generic Types =====

export interface PaginatedResponse<T> {
	items: T[];
	total: number;
	page: number;
	page_size: number;
	total_pages: number;
}

// ===== Suppliers API =====

export async function getSuppliersApi(params?: ListParams): Promise<PaginatedSupplierResponse> {
	const query = listQuery(params);

	const data = await apiRequest<PaginatedSupplierResponse>(`/suppliers?${query.toString()}`);
	// Runtime validation
	return PaginatedSupplierSchema.parse(data);
}

export async function getSupplierApi(id: number): Promise<Supplier> {
	const data = await apiRequest<Supplier>(`/suppliers/${id}`);
	// Runtime validation
	return SupplierSchema.parse(data);
}

export async function createSupplierApi(data: CreateSupplierRequest): Promise<Supplier> {
	return apiRequest<Supplier>("/suppliers", {
		method: "POST",
		body: JSON.stringify(data),
	});
}

export async function updateSupplierApi(
	id: number,
	data: UpdateSupplierRequest,
): Promise<Supplier> {
	return apiRequest<Supplier>(`/suppliers/${id}`, {
		method: "PUT",
		body: JSON.stringify(data),
	});
}

export async function deleteSupplierApi(id: number): Promise<void> {
	return apiRequest<void>(`/suppliers/${id}`, {
		method: "DELETE",
	});
}

export async function deleteSuppliersBulkApi(ids: number[]): Promise<void> {
	return apiRequest<void>("/suppliers", {
		method: "DELETE",
		body: JSON.stringify({ ids }),
	});
}

export async function createSuppliersBulkApi(items: CreateSupplierRequest[]): Promise<Supplier[]> {
	return apiRequest<Supplier[]>("/suppliers/bulk", {
		method: "POST",
		body: JSON.stringify({ items }),
	});
}

// ===== Customers API =====

export async function getCustomersApi(params?: ListParams): Promise<PaginatedCustomerResponse> {
	const query = listQuery(params);

	const data = await apiRequest<PaginatedCustomerResponse>(`/customers?${query.toString()}`);
	// Runtime validation
	return PaginatedCustomerSchema.parse(data);
}

export async function getCustomerApi(id: number): Promise<Customer> {
	const data = await apiRequest<Customer>(`/customers/${id}`);
	// Runtime validation
	return CustomerSchema.parse(data);
}

export async function createCustomerApi(data: CreateCustomerRequest): Promise<Customer> {
	return apiRequest<Customer>("/customers", {
		method: "POST",
		body: JSON.stringify(data),
	});
}

export async function updateCustomerApi(
	id: number,
	data: UpdateCustomerRequest,
): Promise<Customer> {
	return apiRequest<Customer>(`/customers/${id}`, {
		method: "PUT",
		body: JSON.stringify(data),
	});
}

export async function deleteCustomerApi(id: number): Promise<void> {
	return apiRequest<void>(`/customers/${id}`, {
		method: "DELETE",
	});
}

export async function createCustomersBulkApi(items: CreateCustomerRequest[]): Promise<Customer[]> {
	return apiRequest<Customer[]>("/customers/bulk", {
		method: "POST",
		body: JSON.stringify({ items }),
	});
}

export async function deleteCustomersBulkApi(ids: number[]): Promise<void> {
	return apiRequest<void>("/customers", {
		method: "DELETE",
		body: JSON.stringify({ ids }),
	});
}

// ===== Products API =====

export async function getProductsApi(
	params?: ListParams,
): Promise<PaginatedProductWithRelationsResponse> {
	const query = listQuery(params);

	const data = await apiRequest<PaginatedProductWithRelationsResponse>(
		`/products?${query.toString()}`,
	);
	// Runtime validation - now returns products with supplier_name and category_name
	return PaginatedProductWithRelationsSchema.parse(data);
}

export async function getProductApi(id: number): Promise<Product> {
	const data = await apiRequest<Product>(`/products/${id}`);
	// Runtime validation
	return ProductSchema.parse(data);
}

export async function createProductApi(data: CreateProductRequest): Promise<Product> {
	return apiRequest<Product>("/products", {
		method: "POST",
		body: JSON.stringify(data),
	});
}

export async function updateProductApi(id: number, data: UpdateProductRequest): Promise<Product> {
	return apiRequest<Product>(`/products/${id}`, {
		method: "PUT",
		body: JSON.stringify(data),
	});
}

export async function deleteProductApi(id: number): Promise<void> {
	return apiRequest<void>(`/products/${id}`, {
		method: "DELETE",
	});
}

export async function deleteProductsBulkApi(ids: number[]): Promise<void> {
	return apiRequest<void>("/products", {
		method: "DELETE",
		body: JSON.stringify({ ids }),
	});
}

export async function createProductsBulkApi(items: CreateProductRequest[]): Promise<Product[]> {
	return apiRequest<Product[]>("/products/bulk", {
		method: "POST",
		body: JSON.stringify({ items }),
	});
}

// ===== Product Units API =====

export async function getProductUnitsApi(productId: number): Promise<ProductUnit[]> {
	const data = await apiRequest<ProductUnit[]>(`/product-units/product/${productId}`);
	// Runtime validation
	return data.map((item) => ProductUnitSchema.parse(item));
}

export async function getProductUnitApi(id: number): Promise<ProductUnit> {
	const data = await apiRequest<ProductUnit>(`/product-units/${id}`);
	// Runtime validation
	return ProductUnitSchema.parse(data);
}

export async function getProductUnitByBarcodeApi(barcode: string): Promise<ProductUnit> {
	const data = await apiRequest<ProductUnit>(
		`/product-units/barcode/${encodeURIComponent(barcode)}`,
	);
	// Runtime validation
	return ProductUnitSchema.parse(data);
}

export async function getDefaultProductUnitApi(productId: number): Promise<ProductUnit> {
	const data = await apiRequest<ProductUnit>(`/product-units/product/${productId}/default`);
	// Runtime validation
	return ProductUnitSchema.parse(data);
}

export async function createProductUnitApi(data: CreateProductUnitRequest): Promise<ProductUnit> {
	return apiRequest<ProductUnit>("/product-units", {
		method: "POST",
		body: JSON.stringify(data),
	});
}

export async function updateProductUnitApi(
	id: number,
	data: UpdateProductUnitRequest,
): Promise<ProductUnit> {
	return apiRequest<ProductUnit>(`/product-units/${id}`, {
		method: "PUT",
		body: JSON.stringify(data),
	});
}

export async function deleteProductUnitApi(id: number): Promise<void> {
	return apiRequest<void>(`/product-units/${id}`, {
		method: "DELETE",
	});
}

export async function createProductUnitsBulkApi(
	units: CreateProductUnitRequest[],
): Promise<ProductUnit[]> {
	return apiRequest<ProductUnit[]>("/product-units/batch", {
		method: "POST",
		body: JSON.stringify(units),
	});
}

// ===== Inventory Records API =====

export async function getInventoryRecordsApi(
	params?: ListParams,
): Promise<PaginatedInventoryRecordResponse> {
	const query = listQuery(params);

	const data = await apiRequest<PaginatedInventoryRecordResponse>(
		`/inventory-records?${query.toString()}`,
	);
	// Runtime validation
	return PaginatedInventoryRecordSchema.parse(data);
}

export async function getInventoryRecordApi(id: number): Promise<InventoryRecord> {
	const data = await apiRequest<InventoryRecord>(`/inventory-records/${id}`);
	// Runtime validation
	return InventoryRecordSchema.parse(data);
}

export async function getInventoryRecordsByProductApi(
	productId: number,
): Promise<InventoryRecord[]> {
	const data = await apiRequest<InventoryRecord[]>(`/inventory-records/product/${productId}`);
	// Runtime validation
	return data.map((item) => InventoryRecordSchema.parse(item));
}

export async function createInventoryRecordApi(
	data: CreateInventoryRecordRequest,
): Promise<InventoryRecord> {
	return InventoryRecordSchema.parse(
		await apiRequest("/inventory-records", {
			method: "POST",
			body: JSON.stringify(data),
		}),
	);
}

export async function updateInventoryRecordApi(
	id: number,
	data: UpdateInventoryRecordRequest,
): Promise<InventoryRecord> {
	return InventoryRecordSchema.parse(
		await apiRequest(`/inventory-records/${id}`, {
			method: "PUT",
			body: JSON.stringify(data),
		}),
	);
}

export async function deleteInventoryRecordApi(id: number): Promise<void> {
	return apiRequest<void>(`/inventory-records/${id}`, {
		method: "DELETE",
	});
}

// ===== Categories API =====

export async function getCategoriesApi(): Promise<Category[]> {
	const data = await apiRequest<Category[]>("/categories");
	// Runtime validation
	return data.map((item) => CategorySchema.parse(item));
}

export async function getCategoryApi(id: number): Promise<Category> {
	const data = await apiRequest<Category>(`/categories/${id}`);
	// Runtime validation
	return CategorySchema.parse(data);
}

export async function createCategoryApi(data: CreateCategoryRequest): Promise<Category> {
	return apiRequest<Category>("/categories", {
		method: "POST",
		body: JSON.stringify(data),
	});
}

export async function updateCategoryApi(
	id: number,
	data: UpdateCategoryRequest,
): Promise<Category> {
	return apiRequest<Category>(`/categories/${id}`, {
		method: "PUT",
		body: JSON.stringify(data),
	});
}

export async function deleteCategoryApi(id: number): Promise<void> {
	return apiRequest<void>(`/categories/${id}`, {
		method: "DELETE",
	});
}

export async function createCategoriesBulkApi(items: CreateCategoryRequest[]): Promise<Category[]> {
	return apiRequest<Category[]>("/categories/bulk", {
		method: "POST",
		body: JSON.stringify({ items }),
	});
}

export async function deleteCategoriesBulkApi(ids: number[]): Promise<void> {
	return apiRequest<void>("/categories", {
		method: "DELETE",
		body: JSON.stringify({ ids }),
	});
}

// ===== Tags API =====
export async function getTagsApi(): Promise<Tag[]> {
	const data = await apiRequest<Tag[]>("/tags");
	return data.map((item) => TagSchema.parse(item));
}

export async function getTagsWithUsageApi(): Promise<TagWithUsage[]> {
	const data = await apiRequest<TagWithUsage[]>("/tags/with-usage");
	return data.map((item) => TagWithUsageSchema.parse(item));
}

export async function getTagApi(id: number): Promise<Tag> {
	const data = await apiRequest<Tag>(`/tags/${id}`);
	return TagSchema.parse(data);
}

export async function createTagApi(data: CreateTagRequest): Promise<Tag> {
	const result = await apiRequest<Tag>("/tags", {
		method: "POST",
		body: JSON.stringify(data),
	});
	return TagSchema.parse(result);
}

export async function updateTagApi(id: number, data: UpdateTagRequest): Promise<Tag> {
	const result = await apiRequest<Tag>(`/tags/${id}`, {
		method: "PUT",
		body: JSON.stringify(data),
	});
	return TagSchema.parse(result);
}

export async function deleteTagApi(id: number): Promise<void> {
	return apiRequest<void>(`/tags/${id}`, {
		method: "DELETE",
	});
}

export async function createTagsBulkApi(items: CreateTagRequest[]): Promise<Tag[]> {
	return apiRequest<Tag[]>("/tags/bulk", {
		method: "POST",
		body: JSON.stringify({ items }),
	});
}

export async function deleteTagsBulkApi(ids: number[]): Promise<void> {
	return apiRequest<void>("/tags", {
		method: "DELETE",
		body: JSON.stringify({ ids }),
	});
}

// 产品单位标签关联 API
export async function getProductUnitTagsApi(productUnitId: number): Promise<Tag[]> {
	const data = await apiRequest<Tag[]>(`/product-units/${productUnitId}/tags`);
	return data.map((item) => TagSchema.parse(item));
}

export async function setProductUnitTagsApi(
	productUnitId: number,
	tagIds: number[],
): Promise<void> {
	return apiRequest<void>(`/product-units/${productUnitId}/tags`, {
		method: "PUT",
		body: JSON.stringify({ tag_ids: tagIds }),
	});
}

export async function addProductUnitTagApi(productUnitId: number, tagId: number): Promise<void> {
	return apiRequest<void>(`/product-units/${productUnitId}/tags/${tagId}`, {
		method: "POST",
	});
}

export async function removeProductUnitTagApi(productUnitId: number, tagId: number): Promise<void> {
	return apiRequest<void>(`/product-units/${productUnitId}/tags/${tagId}`, {
		method: "DELETE",
	});
}

// ===== Users API =====

export async function getUsersApi(params?: ListParams): Promise<PaginatedUserResponse> {
	const query = listQuery(params);

	const data = await apiRequest<PaginatedUserResponse>(`/users?${query.toString()}`);
	return PaginatedUserSchema.parse(data);
}

export async function getUserApi(id: number): Promise<User> {
	const data = await apiRequest<User>(`/users/${id}`);
	return UserSchema.parse(data);
}

export async function createUserApi(data: CreateUserRequest): Promise<User> {
	return apiRequest<User>("/users", {
		method: "POST",
		body: JSON.stringify(data),
	});
}

export async function updateUserApi(id: number, data: UpdateUserRequest): Promise<User> {
	return apiRequest<User>(`/users/${id}`, {
		method: "PUT",
		body: JSON.stringify(data),
	});
}

export async function deleteUserApi(id: number): Promise<void> {
	return apiRequest<void>(`/users/${id}`, {
		method: "DELETE",
	});
}

export async function deleteUsersBulkApi(ids: number[]): Promise<void> {
	return apiRequest<void>("/users", {
		method: "DELETE",
		body: JSON.stringify({ ids }),
	});
}

// ===== Pricing System API =====

// Customer Groups
export async function getCustomerGroupsApi(): Promise<CustomerGroup[]> {
	const data = await apiRequest<CustomerGroup[]>("/customer-groups");
	return data.map((item) => CustomerGroupSchema.parse(item));
}

export async function getCustomerGroupsWithHierarchyApi(): Promise<CustomerGroup[]> {
	const data = await apiRequest<CustomerGroup[]>("/customer-groups/hierarchy");
	return data.map((item) => CustomerGroupSchema.parse(item));
}

export async function getCustomerGroupApi(id: number): Promise<CustomerGroup> {
	const data = await apiRequest<CustomerGroup>(`/customer-groups/${id}`);
	return CustomerGroupSchema.parse(data);
}

export async function getCustomerGroupAncestorsApi(id: number): Promise<CustomerGroup[]> {
	const data = await apiRequest<CustomerGroup[]>(`/customer-groups/${id}/ancestors`);
	return data.map((item) => CustomerGroupSchema.parse(item));
}

export async function getCustomerGroupDescendantsApi(id: number): Promise<CustomerGroup[]> {
	const data = await apiRequest<CustomerGroup[]>(`/customer-groups/${id}/descendants`);
	return data.map((item) => CustomerGroupSchema.parse(item));
}

export async function createCustomerGroupApi(
	data: CreateCustomerGroupRequest,
): Promise<CustomerGroup> {
	const result = await apiRequest<CustomerGroup>("/customer-groups", {
		method: "POST",
		body: JSON.stringify(data),
	});
	return CustomerGroupSchema.parse(result);
}

export async function updateCustomerGroupApi(
	id: number,
	data: UpdateCustomerGroupRequest,
): Promise<CustomerGroup> {
	const result = await apiRequest<CustomerGroup>(`/customer-groups/${id}`, {
		method: "PUT",
		body: JSON.stringify(data),
	});
	return CustomerGroupSchema.parse(result);
}

export async function deleteCustomerGroupApi(id: number): Promise<void> {
	return apiRequest<void>(`/customer-groups/${id}`, {
		method: "DELETE",
	});
}

export async function createCustomerGroupsBulkApi(
	items: CreateCustomerGroupRequest[],
): Promise<CustomerGroup[]> {
	return apiRequest<CustomerGroup[]>("/customer-groups/bulk", {
		method: "POST",
		body: JSON.stringify({ items }),
	});
}

export async function deleteCustomerGroupsBulkApi(ids: number[]): Promise<void> {
	return apiRequest<void>("/customer-groups", {
		method: "DELETE",
		body: JSON.stringify({ ids }),
	});
}

// Tier Prices
export async function getTierPricesApi(productUnitId?: number): Promise<TierPrice[]> {
	const query = productUnitId ? `?product_unit_id=${productUnitId}` : "";
	const data = await apiRequest<TierPrice[]>(`/tier-prices${query}`);
	return data.map((item) => TierPriceSchema.parse(item));
}

export async function getTierPriceApi(id: number): Promise<TierPrice> {
	const data = await apiRequest<TierPrice>(`/tier-prices/${id}`);
	return TierPriceSchema.parse(data);
}

export async function createTierPriceApi(data: CreateTierPriceRequest): Promise<TierPrice> {
	const result = await apiRequest<TierPrice>("/tier-prices", {
		method: "POST",
		body: JSON.stringify(data),
	});
	return TierPriceSchema.parse(result);
}

export async function batchCreateTierPricesApi(
	data: BatchCreateTierPricesRequest,
): Promise<TierPrice[]> {
	const result = await apiRequest<TierPrice[]>("/tier-prices/batch", {
		method: "POST",
		body: JSON.stringify(data),
	});
	return result.map((item) => TierPriceSchema.parse(item));
}

export async function updateTierPriceApi(
	id: number,
	data: UpdateTierPriceRequest,
): Promise<TierPrice> {
	const result = await apiRequest<TierPrice>(`/tier-prices/${id}`, {
		method: "PUT",
		body: JSON.stringify(data),
	});
	return TierPriceSchema.parse(result);
}

export async function deleteTierPriceApi(id: number): Promise<void> {
	return apiRequest<void>(`/tier-prices/${id}`, {
		method: "DELETE",
	});
}

export async function deleteTierPricesBulkApi(ids: number[]): Promise<void> {
	return apiRequest<void>("/tier-prices", {
		method: "DELETE",
		body: JSON.stringify({ ids }),
	});
}

// Pricing Rules
export async function getPricingRulesApi(params?: {
	target_type?: TargetType;
	target_id?: number;
	scope?: Scope;
	scope_id?: number;
}): Promise<PricingRule[]> {
	const query = new URLSearchParams();
	if (params?.target_type) query.append("target_type", params.target_type);
	if (params?.target_id) query.append("target_id", params.target_id.toString());
	if (params?.scope) query.append("scope", params.scope);
	if (params?.scope_id) query.append("scope_id", params.scope_id.toString());

	const queryString = query.toString();
	const data = await apiRequest<PricingRule[]>(
		`/pricing-rules${queryString ? "?" + queryString : ""}`,
	);
	return data.map((item) => PricingRuleSchema.parse(item));
}

export async function getPricingRuleApi(id: number): Promise<PricingRule> {
	const data = await apiRequest<PricingRule>(`/pricing-rules/${id}`);
	return PricingRuleSchema.parse(data);
}

export async function createPricingRuleApi(data: CreatePricingRuleRequest): Promise<PricingRule> {
	const result = await apiRequest<PricingRule>("/pricing-rules", {
		method: "POST",
		body: JSON.stringify(data),
	});
	return PricingRuleSchema.parse(result);
}

export async function updatePricingRuleApi(
	id: number,
	data: UpdatePricingRuleRequest,
): Promise<PricingRule> {
	const result = await apiRequest<PricingRule>(`/pricing-rules/${id}`, {
		method: "PUT",
		body: JSON.stringify(data),
	});
	return PricingRuleSchema.parse(result);
}

export async function deletePricingRuleApi(id: number): Promise<void> {
	return apiRequest<void>(`/pricing-rules/${id}`, {
		method: "DELETE",
	});
}

export async function createPricingRulesBulkApi(
	items: CreatePricingRuleRequest[],
): Promise<PricingRule[]> {
	return apiRequest<PricingRule[]>("/pricing-rules/bulk", {
		method: "POST",
		body: JSON.stringify({ items }),
	});
}

export async function deletePricingRulesBulkApi(ids: number[]): Promise<void> {
	return apiRequest<void>("/pricing-rules", {
		method: "DELETE",
		body: JSON.stringify({ ids }),
	});
}

// Price Calculation
export async function calculatePriceApi(
	data: CalculatePriceRequest,
	signal?: AbortSignal,
): Promise<PriceCalculationResponse> {
	const result = await apiRequest<PriceCalculationResponse>("/pricing/calculate", {
		signal,
		method: "POST",
		body: JSON.stringify(data),
	});
	return PriceCalculationResponseSchema.parse(result);
}

export async function calculatePriceDetailedApi(
	data: CalculatePriceRequest,
): Promise<DetailedPriceCalculationResponse> {
	const result = await apiRequest<DetailedPriceCalculationResponse>("/pricing/calculate-detailed", {
		method: "POST",
		body: JSON.stringify(data),
	});
	return DetailedPriceCalculationResponseSchema.parse(result);
}

export async function calculateBatchPricesApi(
	data: BatchCalculatePriceRequest,
): Promise<BatchPriceCalculationResponse> {
	const result = await apiRequest<BatchPriceCalculationResponse>("/pricing/calculate-batch", {
		method: "POST",
		body: JSON.stringify(data),
	});
	return BatchPriceCalculationResponseSchema.parse(result);
}
