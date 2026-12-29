<script lang="ts">
	import { resolve } from "$app/paths";

	import * as Sidebar from "#lib/components/ui/sidebar/index.ts";
	import NavMain from "./nav-main.svelte";
	import NavUser from "./nav-user.svelte";
</script>

<Sidebar.Sidebar collapsible="icon">
	<Sidebar.SidebarHeader class="pt-4 pb-1">
		<a
			href={resolve("/app/dashboard")}
			class="flex items-center gap-3 px-2 group-data-[collapsible=icon]:px-0"
			aria-label="螃蟹零售工作台"
		>
			<img src="/crab.svg" alt="" width="34" height="34" />
			<span class="truncate text-lg font-bold group-data-[collapsible=icon]:hidden">螃蟹零售</span>
		</a>
	</Sidebar.SidebarHeader>
	<Sidebar.SidebarContent class="gap-1">
		<NavMain />
	</Sidebar.SidebarContent>
	<Sidebar.SidebarFooter class="border-t"><NavUser /></Sidebar.SidebarFooter>
	<Sidebar.SidebarRail />
</Sidebar.Sidebar>
