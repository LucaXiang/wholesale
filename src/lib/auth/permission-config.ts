import { appNavItems } from "#lib/navigation/app-nav.ts";

export const ACTION_LABELS: Record<string, string> = {
	read: "查看",
	calculate: "核价",
	print: "打印小票",
	refund: "整单退货",
	create: "创建",
	update: "编辑",
	delete: "删除",
	"*": "所有权限",
};

export const RESOURCE_LABELS: Record<string, string> = {
	...Object.fromEntries(appNavItems.map((item) => [item.key, item.title])),
	// Overrides for better permission names
	customers: "客户管理",
	orders: "挂单与报价",
	pricing: "销售核价",
	tier_prices: "阶梯价格",
};

export function getReadablePermission(permission: string): string {
	if (permission === "*") return "超级管理员";

	const [resource, action] = permission.split(":");

	const resourceLabel = RESOURCE_LABELS[resource] || resource;

	if (action === "*") {
		return `${resourceLabel} (所有权限)`;
	}

	const actionLabel = ACTION_LABELS[action] || action;

	return `${resourceLabel}: ${actionLabel}`;
}
