import { writable } from "svelte/store";
import { logoutApi } from "#lib/api/client.ts";
import { LoginResponseSchema, type LoginResponse, type UserInfo } from "#lib/api/schemas.ts";
export { hasPermission } from "#lib/navigation/app-nav.ts";

export type AuthState = { isLoggedIn: boolean; permissions: string[]; user: UserInfo | null };
const anonymous: AuthState = { isLoggedIn: false, permissions: [], user: null };
const key = "auth";
export const auth = writable<AuthState>(anonymous);
let expiration: ReturnType<typeof setTimeout>;

function sync() {
	clearTimeout(expiration);
	const raw = localStorage.getItem(key);
	let credentials;
	try {
		credentials = LoginResponseSchema.safeParse(JSON.parse(raw ?? "null"));
	} catch {
		credentials = null;
	}
	if (!credentials?.success || credentials.data.expires_at * 1000 <= Date.now()) {
		if (raw) localStorage.removeItem(key);
		auth.set(anonymous);
		return;
	}
	const { user, expires_at } = credentials.data;
	auth.set({ isLoggedIn: true, user, permissions: user.permissions });
	expiration = setTimeout(sync, Math.min(2147483647, expires_at * 1000 - Date.now()));
}

if (typeof window !== "undefined") {
	sync();
	window.addEventListener("storage", (e) => {
		if (!e.key || e.key === key) sync();
	});
	window.addEventListener("auth:unauthorized", () => {
		void logout(true);
	});
}
export function login(response: LoginResponse) {
	localStorage.setItem(key, JSON.stringify(response));
	sync();
}
export async function logout(skipBackend = false) {
	const current = localStorage.getItem(key);
	if (!skipBackend) {
		try {
			await logoutApi();
		} catch {
			/* Local sign out must also work offline. */
		}
	}
	if (localStorage.getItem(key) === current) localStorage.removeItem(key);
	sync();
}
