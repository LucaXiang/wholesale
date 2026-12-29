<script lang="ts">
	import { resolve } from "$app/paths";

	import MainLayout from "#lib/layout/MainLayout.svelte";
	import { auth } from "#lib/auth/auth.ts";
	import { goto } from "$app/navigation";
	import { page } from "$app/state";
	import { allowed, navItem, defaultAppHref } from "#lib/navigation/app-nav.ts";
	import type { Snippet } from "svelte";

	let { children }: { children: Snippet } = $props();
	const item = $derived(navItem(page.url.pathname));
	$effect(() => {
		if (!$auth.isLoggedIn)
			void goto(
				resolve(`/login?redirect=${encodeURIComponent(page.url.pathname + page.url.search)}`),
				{ replace: true },
			);
		else if (item && !allowed(item, $auth.permissions))
			void goto(resolve(defaultAppHref), { replace: true });
	});
</script>

{#if $auth.isLoggedIn && (!item || allowed(item, $auth.permissions))}
	{#key $auth.user}
		<MainLayout>{@render children()}</MainLayout>
	{/key}
{/if}
