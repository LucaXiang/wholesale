export type AppNavKey = "dashboard" | "inventory" | "orders" | "customers" | "settings";

export type Permission = AppNavKey | "*";

export type AppNavItem = {
	key: AppNavKey;
	title: string;
	href: string;
};

export const appNavItems: AppNavItem[] = [
	{ key: "dashboard", title: "工作台", href: "/app/dashboard" },
	{ key: "inventory", title: "库存管理", href: "/app/inventory" },
	{ key: "orders", title: "订单处理", href: "/app/orders" },
	{ key: "customers", title: "客户列表", href: "/app/customers" },
	{ key: "settings", title: "系统设置", href: "/app/settings" },
];

export const allAppNavKeys: AppNavKey[] = [
	"dashboard",
	"inventory",
	"orders",
	"customers",
	"settings",
];

export const defaultAppHref = "/app/dashboard";

export const appRouteTitles = Object.fromEntries(appNavItems.map((i) => [i.href, i.title])) as Record<
	string,
	string
>;
