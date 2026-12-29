<script lang="ts">
	import { resolve } from "$app/paths";

	import * as Sidebar from "#lib/components/ui/sidebar/index.ts";
	import { auth } from "#lib/auth/auth.ts";
	import { page } from "$app/state";
	import { afterNavigate } from "$app/navigation";
	import { appNavItems, allowed, navItem } from "#lib/navigation/app-nav.ts";
	import {
		LayoutDashboard,
		ShoppingBasket,
		History,
		Package,
		ClipboardList,
		Users,
		Settings,
		Warehouse,
		Tags,
		Truck,
		FolderTree,
		UserCog,
		UsersRound,
		Receipt,
		ScanBarcode,
	} from "@lucide/svelte";
	const icons = {
		dashboard: LayoutDashboard,
		pos: ShoppingBasket,
		sales: History,
		inventory: Warehouse,
		products: Package,
		categories: FolderTree,
		tags: Tags,
		suppliers: Truck,
		orders: ClipboardList,
		customers: Users,
		customer_groups: UsersRound,
		pricing_rules: Receipt,
		quick_query: ScanBarcode,
		users: UserCog,
		settings: Settings,
	};
	const sidebar = Sidebar.useSidebar();
	afterNavigate(() => sidebar.setOpenMobile(false));
	const groups = $derived(
		Object.groupBy(
			appNavItems.filter((item) => allowed(item, $auth.permissions)),
			(item) => item.group,
		),
	);
	const current = $derived(navItem(page.url.pathname));
</script>

<nav aria-label="主导航">
	{#each Object.entries(groups) as [title, items] (title)}
		<Sidebar.SidebarGroup class="py-1">
			<Sidebar.SidebarGroupLabel>{title}</Sidebar.SidebarGroupLabel>
			<Sidebar.SidebarMenu>
				{#each items as item (item.key)}
					{const Icon = $derived(icons[item.key])}
					<Sidebar.SidebarMenuItem>
						<Sidebar.SidebarMenuButton
							isActive={current === item}
							tooltipContent={item.title}
							class="h-9 gap-3 px-3 text-[.9375rem] [&>svg]:size-[1.13rem]"
						>
							{#snippet child({ props })}
								<a
									{...props}
									href={resolve(item.href)}
									aria-label={item.title}
									aria-current={current === item ? "page" : undefined}
								>
									<Icon /><span>{item.title}</span>
								</a>
							{/snippet}
						</Sidebar.SidebarMenuButton>
					</Sidebar.SidebarMenuItem>
				{/each}
			</Sidebar.SidebarMenu>
		</Sidebar.SidebarGroup>
	{/each}
</nav>
