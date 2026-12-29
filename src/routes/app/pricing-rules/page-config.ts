import RowActions from "#lib/components/custom/row-actions.svelte";
import PricingRuleFormDialog from "#lib/components/custom/pricing-rule-form-dialog.svelte";
import {
	getPricingRulesApi,
	createPricingRuleApi,
	updatePricingRuleApi,
	deletePricingRuleApi,
	createPricingRulesBulkApi,
	deletePricingRulesBulkApi,
	type PricingRule,
	type CreatePricingRuleRequest,
} from "#lib/api/client.ts";
import type { CrudPageConfig } from "#lib/types/crud-page.ts";

function getTargetTypeLabel(type: string): string {
	return type === "GROUP" ? "客户组" : "客户";
}

function getScopeLabel(scope: string): string {
	const labels: Record<string, string> = {
		GLOBAL: "全局",
		CATEGORY: "分类",
		TAG: "标签",
		PRODUCT: "产品",
	};
	return labels[scope] || scope;
}

export const pricingRulesConfig: CrudPageConfig<PricingRule, CreatePricingRuleRequest> = {
	pageKey: "pricing_rules",
	title: "定价规则",
	description: "配置定价规则，支持9层优先级系统（客户 > 组，产品 > 标签 > 分类 > 全局）",

	apis: {
		list: async (params) => {
			const allRules = await getPricingRulesApi();

			// 客户端过滤
			let filtered = [...allRules];
			if (params.search) {
				const q = params.search.toLowerCase();
				filtered = filtered.filter(
					(r) =>
						r.name.toLowerCase().includes(q) ||
						r.description?.toLowerCase().includes(q) ||
						r.target_id.toString().includes(q) ||
						r.scope_id?.toString().includes(q),
				);
			}

			// 客户端排序
			if (params.sortBy) {
				filtered.sort((a, b) => {
					// eslint-disable-next-line @typescript-eslint/no-explicit-any
					const aVal = (a as any)[params.sortBy!];
					// eslint-disable-next-line @typescript-eslint/no-explicit-any
					const bVal = (b as any)[params.sortBy!];

					if (aVal === bVal) return 0;

					// Handle null/undefined
					if (aVal === null || aVal === undefined) return params.sortOrder === 1 ? -1 : 1;
					if (bVal === null || bVal === undefined) return params.sortOrder === 1 ? 1 : -1;

					// String comparison
					if (typeof aVal === "string" && typeof bVal === "string") {
						// For modifier_value strings, parse as numbers for proper sorting
						if (params.sortBy === "modifier_value") {
							const aNum = parseFloat(aVal);
							const bNum = parseFloat(bVal);
							return params.sortOrder === 1 ? aNum - bNum : bNum - aNum;
						}
						return params.sortOrder === 1 ? aVal.localeCompare(bVal) : bVal.localeCompare(aVal);
					}

					// Numeric/Boolean comparison
					if (params.sortOrder === 1) {
						return aVal > bVal ? 1 : -1;
					} else {
						return aVal < bVal ? 1 : -1;
					}
				});
			}

			// 客户端分页
			const total = filtered.length;
			if (params.pageSize === 0) {
				return { items: filtered, total };
			}
			const start = (params.page - 1) * params.pageSize;
			const end = start + params.pageSize;
			const items = filtered.slice(start, end);

			return { items, total };
		},
		create: createPricingRuleApi,
		update: updatePricingRuleApi,
		delete: deletePricingRuleApi,
		createBulk: createPricingRulesBulkApi,
		deleteBulk: (ids) => deletePricingRulesBulkApi(ids.map(Number)),
	},

	columns: [
		{
			key: "name",
			title: "规则名称",
			value: (v) => v.name,
			sortable: true,
			class: "w-[220px] font-medium",
			headerClass: "w-[220px]",
		},
		{
			key: "priority",
			title: "优先级",
			value: (v) => `P${v.priority}`,
			sortable: true,
			class: "w-[90px] text-center font-bold",
			headerClass: "w-[90px] text-center",
		},
		{
			key: "target_type",
			title: "目标类型",
			value: (v) => getTargetTypeLabel(v.target_type),
			sortable: true,
			class: "w-[100px]",
			headerClass: "w-[100px]",
		},
		{
			key: "target_id",
			title: "目标ID",
			value: (v) => `#${v.target_id}`,
			sortable: true,
			class: "w-[90px]",
			headerClass: "w-[90px]",
		},
		{
			key: "scope",
			title: "范围",
			value: (v) => getScopeLabel(v.scope),
			sortable: true,
			class: "w-[90px]",
			headerClass: "w-[90px]",
		},
		{
			key: "scope_id",
			title: "范围ID",
			value: (v) => (v.scope_id ? `#${v.scope_id}` : "-"),
			sortable: true,
			class: "w-[90px]",
			headerClass: "w-[90px]",
		},
		{
			key: "modifier_value",
			title: "调整值",
			value: (v) =>
				`${parseFloat(v.modifier_value) > 0 ? "+" : ""}${v.modifier_value}${v.modifier_type === "PERCENTAGE" ? "%" : " €"}`,
			sortable: true,
			class: "w-[110px]",
			headerClass: "w-[110px]",
		},
		{
			key: "is_active",
			title: "状态",
			value: (v) => (v.is_active ? "启用" : "禁用"),
			sortable: true,
			class: "w-[90px]",
			headerClass: "w-[90px]",
		},
		{
			key: "created_at",
			title: "创建时间",
			value: (v) => {
				if (!v.created_at) return "-";
				return new Date(v.created_at).toLocaleString("zh-CN");
			},
			sortable: true,
			class: "w-[160px]",
			headerClass: "w-[160px]",
		},
		{ key: "actions", title: "操作", renderComponent: RowActions, sticky: "right" },
	],

	formComponent: PricingRuleFormDialog,

	deleteConfirmMessage: (rule) => {
		return `确定要删除定价规则 "${rule.name}" 吗？\n\n规则详情：\n- 优先级: ${rule.priority}\n- 目标: ${getTargetTypeLabel(rule.target_type)} #${rule.target_id}\n- 范围: ${getScopeLabel(rule.scope)}${rule.scope_id ? ` #${rule.scope_id}` : ""}\n- 调整: ${rule.modifier_value}${rule.modifier_type === "PERCENTAGE" ? "%" : " €"}\n\n删除后，相关客户将不再享受此价格优惠。\n\n此操作无法撤销！`;
	},
};
