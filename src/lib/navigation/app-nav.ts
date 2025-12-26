export type AppNavKey = "dashboard" | "inventory" | "orders" | "customers" | "users" | "settings" | "products" | "suppliers" | "categories" | "barcode-test";

export type Permission = string;

export type AppNavItem = {
	key: AppNavKey;
	title: string;
	href: string;
};

export const appNavItems: AppNavItem[] = [
	{ key: "dashboard", title: "工作台", href: "/app/dashboard" },
	{ key: "products", title: "商品管理", href: "/app/products" },
	{ key: "categories", title: "分类管理", href: "/app/categories" },
	{ key: "inventory", title: "库存管理", href: "/app/inventory" },
	{ key: "suppliers", title: "供应商管理", href: "/app/suppliers" },
	{ key: "orders", title: "订单处理", href: "/app/orders" },
	{ key: "customers", title: "客户列表", href: "/app/customers" },
	{ key: "barcode-test", title: "条形码测试", href: "/app/barcode-test" },
	{ key: "users", title: "用户管理", href: "/app/users" },
	{ key: "settings", title: "系统设置", href: "/app/settings" },
];

export const allAppNavKeys: AppNavKey[] = [
	"dashboard",
	"products",
	"categories",
	"inventory",
	"suppliers",
	"orders",
	"customers",
	"barcode-test",
	"users",
	"settings",
];

export const defaultAppHref = "/app/dashboard";

export const appRouteTitles = Object.fromEntries(appNavItems.map((i) => [i.href, i.title])) as Record<
	string,
	string
>;
