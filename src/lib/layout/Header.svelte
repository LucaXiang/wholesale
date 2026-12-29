<script lang="ts">
	import { resolve } from "$app/paths";

	import { SidebarTrigger } from "#lib/components/ui/sidebar/index.ts";
	import { canUse, navItem } from "#lib/navigation/app-nav.ts";
	import { page } from "$app/state";
	import { auth } from "#lib/auth/auth.ts";
	import { ScanBarcode } from "@lucide/svelte";
	const item = $derived(navItem(page.url.pathname));
</script>

<svelte:head><title>{item?.title} · 螃蟹零售</title></svelte:head>
<header
	class="sticky top-0 z-30 flex min-h-14 shrink-0 items-center gap-3 border-b bg-(--bar) px-4 backdrop-blur-xl md:px-7"
>
	<SidebarTrigger aria-label="切换侧边栏" class="size-9" />
	<span class="text-muted-foreground text-sm">{item?.group}</span>
	<span class="text-muted-foreground" aria-hidden="true">/</span>
	<span class="text-sm font-semibold">{item?.title}</span>
	{#if canUse("quick_query:read", $auth.permissions) && item?.key !== "quick_query"}
		<a
			class="text-primary ml-auto flex min-h-11 items-center gap-2 text-sm font-medium"
			href={resolve("/app/quick-query")}
			aria-label="快速查价"
		>
			<ScanBarcode size={20} /><span class="hidden sm:inline">快速查价</span>
		</a>
	{/if}
</header>

<style>
	header {
		container: toolbar / inline-size;
	}
	@container toolbar (max-width: 17rem) {
		header > span:not(:last-of-type) {
			display: none;
		}
	}
</style>
