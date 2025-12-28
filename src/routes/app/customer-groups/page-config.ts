import CustomerGroupFormDialog from '$lib/components/custom/customer-group-form-dialog.svelte';
import CustomerGroupColorCell from './customer-group-color-cell.svelte';
import CustomerGroupActionsAdapter from './actions-adapter/+page.svelte';
import {
	getCustomerGroupsApi,
	createCustomerGroupApi,
	updateCustomerGroupApi,
	deleteCustomerGroupApi,
	createCustomerGroupsBulkApi,
	deleteCustomerGroupsBulkApi,
	type CustomerGroup,
	type CreateCustomerGroupRequest
} from '$lib/api/client';
import type { CrudPageConfig } from '$lib/types/crud-page';

export const customerGroupsConfig: CrudPageConfig<CustomerGroup, CreateCustomerGroupRequest> = {
	pageKey: 'customer_groups',
	title: '客户组',
	description: '管理客户分组，用于定价规则和客户分类，支持层级结构',

	apis: {
		list: async (params) => {
			const allGroups = await getCustomerGroupsApi();

			// 客户端过滤
			let filtered = [...allGroups];
			if (params.search) {
				const q = params.search.toLowerCase();
				filtered = filtered.filter(
					(g) =>
						g.name.toLowerCase().includes(q) ||
						g.description?.toLowerCase().includes(q)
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
					if (aVal === null || aVal === undefined)
						return params.sortOrder === 1 ? -1 : 1;
					if (bVal === null || bVal === undefined)
						return params.sortOrder === 1 ? 1 : -1;

					// String comparison
					if (typeof aVal === 'string' && typeof bVal === 'string') {
						return params.sortOrder === 1
							? aVal.localeCompare(bVal)
							: bVal.localeCompare(aVal);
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
		create: createCustomerGroupApi,
		update: updateCustomerGroupApi,
		delete: deleteCustomerGroupApi,
		createBulk: createCustomerGroupsBulkApi,
		deleteBulk: (ids) => deleteCustomerGroupsBulkApi(ids.map(Number))
	},

	csvFields: [
		{ key: 'name', header: '组名称', required: true },
		{ key: 'description', header: '描述' },
		{ key: 'parent_group_id', header: '父组ID', type: 'number' },
		{ key: 'color', header: '颜色' }
	],

	columns: [
		{
			key: 'name',
			title: '组名称',
			value: (v) => v.name,
			sortable: true,
			class: 'w-[200px] font-medium',
			headerClass: 'w-[200px]'
		},
		{
			key: 'description',
			title: '描述',
			value: (v) => v.description || '-',
			sortable: true,
			class: 'w-[300px]',
			headerClass: 'w-[300px]'
		},
		{
			key: 'parent_group_id',
			title: '父组ID',
			value: (v) => (v.parent_group_id ? `#${v.parent_group_id}` : '顶级组'),
			sortable: true,
			class: 'w-[120px]',
			headerClass: 'w-[120px]'
		},
		{
			key: 'color',
			title: '颜色',
			sortable: false,
			renderComponent: CustomerGroupColorCell,
			class: 'w-[150px]',
			headerClass: 'w-[150px]'
		},
		{
			key: 'is_active',
			title: '状态',
			value: (v) => (v.is_active ? '启用' : '禁用'),
			sortable: true,
			class: 'w-[100px]',
			headerClass: 'w-[100px]'
		},
		{
			key: 'created_at',
			title: '创建时间',
			value: (v) => {
				if (!v.created_at) return '-';
				return new Date(v.created_at).toLocaleString('zh-CN');
			},
			sortable: true,
			class: 'w-[180px]',
			headerClass: 'w-[180px]'
		},
		{
			key: 'actions',
			title: '操作',
			sortable: false,
			renderComponent: CustomerGroupActionsAdapter,
			sticky: 'right',
			class: 'w-[100px]',
			headerClass: 'w-[100px]'
		}
	],

	formComponent: CustomerGroupFormDialog,

	deleteConfirmMessage: (group) => {
		return `确定要删除客户组 "${group.name}" 吗？\n\n此操作将影响：\n- 关联的客户将失去组归属\n- 相关的定价规则可能失效\n- 子组将变为顶级组\n\n此操作无法撤销！`;
	}
};
