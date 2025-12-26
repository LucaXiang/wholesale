// API Client for communicating with the backend

let API_BASE: string | null = null;

/**
 * Check if running in Tauri environment
 */
function isTauri(): boolean {
	return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

/**
 * Get API base URL dynamically
 * - In Tauri: calls backend command to get actual server port
 * - In browser: uses VITE_API_URL env var or default
 */
async function getApiBaseUrl(): Promise<string> {
	if (API_BASE) {
		return API_BASE;
	}

	if (isTauri()) {
		try {
			const { invoke } = await import('@tauri-apps/api/core');
			API_BASE = await invoke<string>('get_api_url');
			console.log('API base URL (Tauri):', API_BASE);
			return API_BASE;
		} catch (err) {
			console.error('Failed to get API URL from Tauri:', err);
			// Fallback to default
			API_BASE = 'http://localhost:3000/api';
			return API_BASE;
		}
	} else {
		// Browser mode: use environment variable
		API_BASE = (import.meta.env.VITE_API_URL as string) || 'http://localhost:3000/api';
		console.log('API base URL (Browser):', API_BASE);
		return API_BASE;
	}
}

export class ApiError extends Error {
	code?: string;

	constructor(message: string, code?: string) {
		super(message);
		this.name = 'ApiError';
		this.code = code;
	}
}

export async function apiRequest<T>(
	endpoint: string,
	options?: RequestInit
): Promise<T> {
	const baseUrl = await getApiBaseUrl();
	const token = localStorage.getItem('auth_token');

	const response = await fetch(`${baseUrl}${endpoint}`, {
		...options,
		headers: {
			'Content-Type': 'application/json',
			...(token && { Authorization: `Bearer ${token}` }),
			...options?.headers,
		},
	});

	if (!response.ok) {
		if (response.status === 401 && typeof window !== 'undefined') {
			window.dispatchEvent(new CustomEvent('auth:unauthorized'));
		}

		let error;
		try {
			error = await response.json();
		} catch {
			throw new ApiError('Request failed', 'UNKNOWN_ERROR');
		}
		
		// Handle nested error object from backend ({ error: { message: "...", ... } })
		if (error.error && error.error.message) {
			throw new ApiError(error.error.message, error.error.code);
		}
		
		throw new ApiError(error.message || 'Request failed', error.code);
	}

	return response.json();
}

// ===== Auth API =====

export interface LoginRequest {
	username: string;
	password: string;
}

export interface UserInfo {
	id: number;
	username: string;
	permissions: string[];
}

export interface LoginResponse {
	token: string;
	user: UserInfo;
	expires_at: number;
}

export async function loginApi(username: string, password: string): Promise<LoginResponse> {
	return apiRequest<LoginResponse>('/auth/login', {
		method: 'POST',
		body: JSON.stringify({ username, password }),
	});
}

export async function logoutApi(): Promise<void> {
	return apiRequest<void>('/auth/logout', {
		method: 'POST',
		body: JSON.stringify({}),
	});
}

export async function getMeApi(): Promise<UserInfo> {
	return apiRequest<UserInfo>('/auth/me');
}

// ===== Suppliers API =====

export interface Supplier {
	id: number;
	name: string;
	contact_person?: string;
	phone?: string;
	email?: string;
	address?: string;
	nif?: string;
	postal_code?: string;
	city?: string;
	province?: string;
	country?: string;
	is_active: boolean;
}

export interface CreateSupplierRequest {
	name: string;
	contact_person?: string;
	phone?: string;
	email?: string;
	address?: string;
	nif?: string;
	postal_code?: string;
	city?: string;
	province?: string;
	country?: string;
}

export interface UpdateSupplierRequest {
	name?: string;
	contact_person?: string;
	phone?: string;
	email?: string;
	address?: string;
	nif?: string;
	postal_code?: string;
	city?: string;
	province?: string;
	country?: string;
}

export interface PaginatedResponse<T> {
    items: T[];
    total: number;
    page: number;
    page_size: number;
    total_pages: number;
}

export async function getSuppliersApi(params?: { 
    page?: number; 
    pageSize?: number; 
    search?: string; 
    searchKey?: string 
}): Promise<PaginatedResponse<Supplier>> {
    const query = new URLSearchParams();
    if (params?.page) query.append('page', params.page.toString());
    if (params?.pageSize) query.append('page_size', params.pageSize.toString());
    if (params?.search) query.append('search', params.search);
    if (params?.searchKey) query.append('search_key', params.searchKey);

	return apiRequest<PaginatedResponse<Supplier>>(`/suppliers?${query.toString()}`);
}

export async function getSupplierApi(id: number): Promise<Supplier> {
	return apiRequest<Supplier>(`/suppliers/${id}`);
}

export async function createSupplierApi(data: CreateSupplierRequest): Promise<Supplier> {
	return apiRequest<Supplier>('/suppliers', {
		method: 'POST',
		body: JSON.stringify(data),
	});
}

export async function updateSupplierApi(id: number, data: UpdateSupplierRequest): Promise<Supplier> {
	return apiRequest<Supplier>(`/suppliers/${id}`, {
		method: 'PUT',
		body: JSON.stringify(data),
	});
}

export async function deleteSupplierApi(id: number): Promise<void> {
	return apiRequest<void>(`/suppliers/${id}`, {
		method: 'DELETE',
	});
}

export async function deleteSuppliersBulkApi(ids: number[]): Promise<void> {
	return apiRequest<void>('/suppliers', {
		method: 'DELETE',
		body: JSON.stringify({ ids }),
	});
}

export async function createSuppliersBulkApi(items: CreateSupplierRequest[]): Promise<Supplier[]> {
	return apiRequest<Supplier[]>('/suppliers/bulk', {
		method: 'POST',
		body: JSON.stringify({ items }),
	});
}

// ===== Customers API =====

export interface Customer {
	id: number;
	name: string;
	contact_person?: string;
	phone?: string;
	email?: string;
	address?: string;
	nif?: string;
	postal_code?: string;
	city?: string;
	province?: string;
	country?: string;
	is_active: boolean;
}

export interface CreateCustomerRequest {
	name: string;
	contact_person?: string;
	phone?: string;
	email?: string;
	address?: string;
	nif?: string;
	postal_code?: string;
	city?: string;
	province?: string;
	country?: string;
}

export interface UpdateCustomerRequest {
	name?: string;
	contact_person?: string;
	phone?: string;
	email?: string;
	address?: string;
	nif?: string;
	postal_code?: string;
	city?: string;
	province?: string;
	country?: string;
}

export async function getCustomersApi(): Promise<Customer[]> {
	return apiRequest<Customer[]>('/customers');
}

export async function getCustomerApi(id: number): Promise<Customer> {
	return apiRequest<Customer>(`/customers/${id}`);
}

export async function createCustomerApi(data: CreateCustomerRequest): Promise<Customer> {
	return apiRequest<Customer>('/customers', {
		method: 'POST',
		body: JSON.stringify(data),
	});
}

export async function updateCustomerApi(id: number, data: UpdateCustomerRequest): Promise<Customer> {
	return apiRequest<Customer>(`/customers/${id}`, {
		method: 'PUT',
		body: JSON.stringify(data),
	});
}

export async function deleteCustomerApi(id: number): Promise<void> {
	return apiRequest<void>(`/customers/${id}`, {
		method: 'DELETE',
	});
}

// ===== Products API =====

export interface Product {
	id: number;
	supplier_id: number;
	name: string;
	sku: string;
	product_id?: number;
	barcode?: string;
	description?: string;
	tax_rate: number;
	price: number;
	stock_quantity: number;
	category?: string;
	category_id?: number;
	is_active: boolean;
}

export interface CreateProductRequest {
	supplier_id: number;
	name: string;
	sku: string;
	product_id?: number;
	barcode?: string;
	description?: string;
	tax_rate: number;
	price: number;
	stock_quantity: number;
	category?: string;
	category_id?: number;
}

export interface UpdateProductRequest {
	supplier_id?: number;
	name?: string;
	product_id?: number;
	barcode?: string;
	description?: string;
	tax_rate?: number;
	price?: number;
	category?: string;
	category_id?: number;
}

export async function getProductsApi(params?: { 
    page?: number; 
    pageSize?: number; 
    search?: string; 
    searchKey?: string 
}): Promise<PaginatedResponse<Product>> {
    const query = new URLSearchParams();
    if (params?.page) query.append('page', params.page.toString());
    if (params?.pageSize) query.append('page_size', params.pageSize.toString());
    if (params?.search) query.append('search', params.search);
    if (params?.searchKey) query.append('search_key', params.searchKey);

	return apiRequest<PaginatedResponse<Product>>(`/products?${query.toString()}`);
}

export async function getProductApi(id: number): Promise<Product> {
	return apiRequest<Product>(`/products/${id}`);
}

export async function createProductApi(data: CreateProductRequest): Promise<Product> {
	return apiRequest<Product>('/products', {
		method: 'POST',
		body: JSON.stringify(data),
	});
}

export async function updateProductApi(id: number, data: UpdateProductRequest): Promise<Product> {
	return apiRequest<Product>(`/products/${id}`, {
		method: 'PUT',
		body: JSON.stringify(data),
	});
}

export async function deleteProductApi(id: number): Promise<void> {
	return apiRequest<void>(`/products/${id}`, {
		method: 'DELETE',
	});
}

export async function deleteProductsBulkApi(ids: number[]): Promise<void> {
	return apiRequest<void>('/products', {
		method: 'DELETE',
		body: JSON.stringify({ ids }),
	});
}

export async function createProductsBulkApi(items: CreateProductRequest[]): Promise<Product[]> {
	return apiRequest<Product[]>('/products/bulk', {
		method: 'POST',
		body: JSON.stringify({ items }),
	});
}

// ===== Inventory Records API =====

export interface InventoryRecord {
	id: number;
	product_id: number;
	record_type: 'IN' | 'OUT';
	quantity: number;
	unit_price: number;
	total_price: number;
	note?: string;
}

export interface CreateInventoryRecordRequest {
	product_id: number;
	record_type: 'IN' | 'OUT';
	quantity: number;
	unit_price: number;
	total_price: number;
	note?: string;
}

export interface UpdateInventoryRecordRequest {
	record_type?: 'IN' | 'OUT';
	quantity?: number;
	unit_price?: number;
	total_price?: number;
	note?: string;
}

export async function getInventoryRecordsApi(): Promise<InventoryRecord[]> {
	return apiRequest<InventoryRecord[]>('/inventory-records');
}

export async function getInventoryRecordApi(id: number): Promise<InventoryRecord> {
	return apiRequest<InventoryRecord>(`/inventory-records/${id}`);
}

export async function getInventoryRecordsByProductApi(productId: number): Promise<InventoryRecord[]> {
	return apiRequest<InventoryRecord[]>(`/inventory-records/product/${productId}`);
}

export async function createInventoryRecordApi(data: CreateInventoryRecordRequest): Promise<InventoryRecord> {
	return apiRequest<InventoryRecord>('/inventory-records', {
		method: 'POST',
		body: JSON.stringify(data),
	});
}

export async function updateInventoryRecordApi(id: number, data: UpdateInventoryRecordRequest): Promise<InventoryRecord> {
	return apiRequest<InventoryRecord>(`/inventory-records/${id}`, {
		method: 'PUT',
		body: JSON.stringify(data),
	});
}

export async function deleteInventoryRecordApi(id: number): Promise<void> {
	return apiRequest<void>(`/inventory-records/${id}`, {
		method: 'DELETE',
	});
}

// ===== Categories API =====

export interface Category {
    id: number;
    name: string;
    description?: string;
    is_active: boolean;
}

export interface CreateCategoryRequest {
    name: string;
    description?: string;
    is_active?: boolean;
}

export interface UpdateCategoryRequest {
    name?: string;
    description?: string;
    is_active?: boolean;
}

export async function getCategoriesApi(): Promise<Category[]> {
    return apiRequest<Category[]>('/categories');
}

export async function getCategoryApi(id: number): Promise<Category> {
    return apiRequest<Category>(`/categories/${id}`);
}

export async function createCategoryApi(data: CreateCategoryRequest): Promise<Category> {
    return apiRequest<Category>('/categories', {
        method: 'POST',
        body: JSON.stringify(data),
    });
}

export async function updateCategoryApi(id: number, data: UpdateCategoryRequest): Promise<Category> {
    return apiRequest<Category>(`/categories/${id}`, {
        method: 'PUT',
        body: JSON.stringify(data),
    });
}

export async function deleteCategoryApi(id: number): Promise<void> {
    return apiRequest<void>(`/categories/${id}`, {
        method: 'DELETE',
    });
}
