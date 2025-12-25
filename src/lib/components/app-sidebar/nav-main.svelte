<script lang="ts">
	import * as Sidebar from "$lib/components/ui/sidebar";
	import { auth } from "$lib/auth/auth";
	import { goto, activeRoute } from "@roxi/routify";
	import { appNavItems, type AppNavKey, type Permission } from "$lib/navigation/app-nav";
	import { LayoutDashboard, Package, ShoppingCart, Users, Settings } from "@lucide/svelte";

	const iconByKey = {
		dashboard: LayoutDashboard,
		inventory: Package,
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

	let currentUrl = $state("");
	let navigate = $state((_path: string) => {});

	$effect(() => {
		const unsub = activeRoute.subscribe((route) => {
			currentUrl = route?.url || "";
		});
		const unsubGoto = goto.subscribe((fn) => {
			if (fn) navigate = fn;
		});
		return () => {
			unsub();
			unsubGoto();
		};
	});
</script>

<Sidebar.SidebarGroup>
	<Sidebar.SidebarGroupLabel>平台</Sidebar.SidebarGroupLabel>
	<Sidebar.SidebarMenu>
		{#each items as item (item.href)}
			<Sidebar.SidebarMenuItem>
				<Sidebar.SidebarMenuButton
					isActive={currentUrl === item.href || currentUrl.startsWith(`${item.href}/`)}
					tooltipContent={item.title}
					onclick={() => navigate(item.href)}
				>
					{@const Icon = item.icon}
					<Icon />
					<span>{item.title}</span>
				</Sidebar.SidebarMenuButton>
			</Sidebar.SidebarMenuItem>
		{/each}
	</Sidebar.SidebarMenu>
</Sidebar.SidebarGroup>
