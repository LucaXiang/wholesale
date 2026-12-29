export type Permission = string;

export const appNavItems = [
	{ key: "pos", title: "收银台", href: "/app/pos", group: "门店", permission: "sales:create" },
	{ key: "sales", title: "销售记录", href: "/app/sales", group: "门店", permission: "sales:read" },
	{ key: "dashboard", title: "工作台", href: "/app/dashboard", group: "业务", permission: null },
	{
		key: "quick_query",
		title: "快速查价",
		href: "/app/quick-query",
		group: "业务",
		permission: "quick_query:read",
	},
	{
		key: "orders",
		title: "挂单与报价",
		href: "/app/orders",
		group: "业务",
		permission: "orders:read",
	},
	{
		key: "inventory",
		title: "库存管理",
		href: "/app/inventory",
		group: "业务",
		permission: "inventory:read",
	},
	{
		key: "products",
		title: "商品管理",
		href: "/app/products",
		group: "商品",
		permission: "products:read",
	},
	{
		key: "categories",
		title: "分类管理",
		href: "/app/categories",
		group: "商品",
		permission: "categories:read",
	},
	{ key: "tags", title: "标签管理", href: "/app/tags", group: "商品", permission: "tags:read" },
	{
		key: "pricing_rules",
		title: "定价规则",
		href: "/app/pricing-rules",
		group: "商品",
		permission: "pricing_rules:read",
	},
	{
		key: "customers",
		title: "客户列表",
		href: "/app/customers",
		group: "往来",
		permission: "customers:read",
	},
	{
		key: "customer_groups",
		title: "客户组管理",
		href: "/app/customer-groups",
		group: "往来",
		permission: "customer_groups:read",
	},
	{
		key: "suppliers",
		title: "供应商管理",
		href: "/app/suppliers",
		group: "往来",
		permission: "suppliers:read",
	},
	{ key: "users", title: "用户管理", href: "/app/users", group: "系统", permission: "*" },
	{
		key: "settings",
		title: "系统设置",
		href: "/app/settings",
		group: "系统",
		permission: "settings:read",
	},
] as const;

export type AppNavItem = (typeof appNavItems)[number];
export type AppNavKey = AppNavItem["key"];
export const defaultAppHref = "/app/dashboard";
export const home = (grants: readonly string[]) =>
	canUse("sales:create", grants) ? "/app/pos" : defaultAppHref;

export function hasPermission(required: string, grants: readonly string[]) {
	return (
		grants.includes("*") ||
		grants.includes(required) ||
		(required.includes(":") && grants.includes(required.split(":")[0] + ":*"))
	);
}
export function navItem(path: string) {
	return appNavItems.find((item) => path === item.href || path.startsWith(item.href + "/"));
}
export function allowed(item: AppNavItem, grants: readonly string[]) {
	return item.permission === null || canUse(item.permission, grants);
}
export function destination(target: string | null, grants: readonly string[]) {
	if (!target) return home(grants);
	if (!target.startsWith("/app/")) return defaultAppHref;
	const url = new URL(target, "https://local.invalid");
	const item = navItem(url.pathname);
	return item && allowed(item, grants) ? url.pathname + url.search + url.hash : defaultAppHref;
}

// Cross-resource reads are explicit. Never grant access to customer data implicitly.
export const dependencies: Record<string, readonly string[]> = {
	"sales:create": ["sales:read", "products:read", "pricing:calculate"],
	"sales:print": ["sales:read"],
	"sales:refund": ["sales:read"],
	"quick_query:read": [
		"products:read",
		"customers:read",
		"customer_groups:read",
		"pricing_rules:read",
	],
	"orders:create": ["products:read", "pricing:calculate"],
	"inventory:create": ["products:read"],
	"products:create": ["categories:read", "suppliers:read"],
	"products:update": ["categories:read", "suppliers:read"],
};
export function canUse(permission: string, grants: readonly string[]) {
	return (
		hasPermission(permission, grants) &&
		(dependencies[permission] ?? []).every((required) => hasPermission(required, grants))
	);
}
