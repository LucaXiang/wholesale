<script lang="ts">
	import AppSidebar from "#lib/components/app-sidebar/app-sidebar.svelte";
	import Header from "./Header.svelte";
	import * as Sidebar from "#lib/components/ui/sidebar/index.ts";
	import { Toaster } from "#lib/components/ui/sonner/index.ts";
	import MessageBox from "#lib/components/MessageBox.svelte";
	import type { Snippet } from "svelte";
	import { afterNavigate } from "$app/navigation";
	let { children }: { children: Snippet } = $props();
	let pane = $state<HTMLElement | null>(null);
	let open = $state(!document.cookie.includes("sidebar:state=false"));
	afterNavigate(({ from, to }) => {
		if (from?.url.pathname !== to?.url.pathname) pane?.scrollTo(0, 0);
	});
</script>

<Sidebar.SidebarProvider bind:open>
	<AppSidebar />
	<Sidebar.SidebarInset bind:ref={pane} class="h-svh min-w-0 overflow-x-hidden overflow-y-auto">
		<Header />
		<div class="workspace">{@render children()}</div>
	</Sidebar.SidebarInset>
</Sidebar.SidebarProvider>
<Toaster />
<MessageBox />
