import { redirect } from "@sveltejs/kit";
import { get } from "svelte/store";
import { auth } from "#lib/auth/auth.ts";
import { allowed, defaultAppHref, navItem } from "#lib/navigation/app-nav.ts";
import type { LayoutLoad } from "./$types";

export const load: LayoutLoad = ({ url }) => {
	const { isLoggedIn, permissions } = get(auth);
	if (!isLoggedIn)
		redirect(307, "/login?redirect=" + encodeURIComponent(url.pathname + url.search));
	const item = navItem(url.pathname);
	if (!item || !allowed(item, permissions)) redirect(307, defaultAppHref);
	return { isLoggedIn, permissions };
};
