<script lang="ts">
	import * as Sidebar from "$lib/components/ui/sidebar";
	import { auth } from "$lib/auth/auth";
	import { goto } from "$app/navigation";
	import { page } from "$app/stores";
	import { appNavItems, type AppNavKey, type Permission } from "$lib/navigation/app-nav";
	import { LayoutDashboard, Package, ShoppingCart, Users, Settings, Tag, Truck, FolderTree } from "@lucide/svelte";

	const iconByKey = {
		dashboard: LayoutDashboard,
		inventory: Package,
		products: Tag,
        categories: FolderTree,
		suppliers: Truck,
		orders: ShoppingCart,
		customers: Users,
		settings: Settings,
	} satisfies Record<AppNavKey, typeof LayoutDashboard>;

	const allItems = appNavItems.map((item) => ({
		...item,
		icon: iconByKey[item.key],
	}));

	let permissions = $state<Permission[]>([]);
	$effect(() => auth.subscribe((state) => (permissions = state.permissions)));

	const items = $derived(allItems.filter((item) => permissions.includes("*") || permissions.includes(item.key)));

	const currentUrl = $derived($page.url.pathname);
</script>

<Sidebar.SidebarGroup>
	<Sidebar.SidebarGroupLabel>平台</Sidebar.SidebarGroupLabel>
	<Sidebar.SidebarMenu>
		{#each items as item (item.href)}
			<Sidebar.SidebarMenuItem>
				<Sidebar.SidebarMenuButton
					isActive={currentUrl === item.href || currentUrl.startsWith(`${item.href}/`)}
					tooltipContent={item.title}
					onclick={() => goto(item.href)}
				>
					{@const Icon = item.icon}
					<Icon />
					<span>{item.title}</span>
				</Sidebar.SidebarMenuButton>
			</Sidebar.SidebarMenuItem>
		{/each}
	</Sidebar.SidebarMenu>
</Sidebar.SidebarGroup>
