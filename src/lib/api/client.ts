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
	});
}

export async function getMeApi(): Promise<UserInfo> {
	return apiRequest<UserInfo>('/auth/me');
}
