import { writable } from "svelte/store";
import type { AppNavKey, Permission } from "$lib/navigation/app-nav";
import { allAppNavKeys } from "$lib/navigation/app-nav";
import { logoutApi } from "$lib/api/client";

export type AuthState = {
	isLoggedIn: boolean;
	permissions: Permission[];
};

const STORAGE_KEY = "auth";

function loadInitialState(): AuthState {
	if (typeof window === "undefined") return { isLoggedIn: false, permissions: [] };
	try {
		const raw = localStorage.getItem(STORAGE_KEY);
		if (!raw) return { isLoggedIn: false, permissions: [] };
		const parsed = JSON.parse(raw) as Partial<AuthState>;
		const permissions = Array.isArray(parsed.permissions)
			? (parsed.permissions.filter((p): p is Permission => typeof p === "string") as Permission[])
			: [];
		return { isLoggedIn: Boolean(parsed.isLoggedIn), permissions };
	} catch {
		return { isLoggedIn: false, permissions: [] };
	}
}

function persist(state: AuthState) {
	if (typeof window === "undefined") return;
	localStorage.setItem(STORAGE_KEY, JSON.stringify(state));
}

export const auth = writable<AuthState>(loadInitialState());

if (typeof window !== "undefined") {
	window.addEventListener("storage", (e) => {
		if (e.key !== STORAGE_KEY) return;
		auth.set(loadInitialState());
	});

	window.addEventListener("auth:unauthorized", () => {
		logout(true);
	});
}

export function login(options?: { permissions?: Permission[] }) {
	const permissions = Array.isArray(options?.permissions) ? options?.permissions : allAppNavKeys;
	const next = { isLoggedIn: true, permissions } satisfies AuthState;
	persist(next);
	auth.set(next);
}

export async function logout(skipBackend = false) {
	if (!skipBackend) {
		try {
			await logoutApi();
		} catch (e) {
			console.error("Logout failed", e);
		}
	}

	if (typeof window !== "undefined") {
		localStorage.removeItem("auth_token");
	}

	const next = { isLoggedIn: false, permissions: [] } satisfies AuthState;
	persist(next);
	auth.set(next);
}
