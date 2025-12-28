import TagFormDialog from '$lib/components/custom/tag-form-dialog.svelte';
import TagActionsAdapter from './actions-adapter/+page.svelte';
import {
	getTagsWithUsageApi,
	createTagApi,
	updateTagApi,
	deleteTagApi,
	createTagsBulkApi,
	deleteTagsBulkApi,
	type TagWithUsage,
	type CreateTagRequest
} from '$lib/api/client';
import type { CrudPageConfig } from '$lib/types/crud-page';
import TagColorCell from './tag-color-cell.svelte';
import TagTypeCell from './tag-type-cell.svelte';
import TagStatusCell from './tag-status-cell.svelte';

export const tagsConfig: CrudPageConfig<TagWithUsage, CreateTagRequest> = {
	pageKey: 'tags',
	title: '标签',
	description: '管理商品标签，用于分类和标识商品特性',

	apis: {
		list: async (params) => {
			const allTags = await getTagsWithUsageApi();

			// 客户端过滤
			let filtered = [...allTags];
			if (params.search) {
				const q = params.search.toLowerCase();
				filtered = filtered.filter((t) => t.name.toLowerCase().includes(q));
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
					if (typeof aVal === 'string' && typeof bVal === 'string') {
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
		create: async (data) => {
			const tag = await createTagApi(data);
			return { ...tag, usage_count: 0 } as TagWithUsage;
		},
		update: async (id, data) => {
			const tag = await updateTagApi(id, data);
			return { ...tag, usage_count: 0 } as TagWithUsage;
		},
		delete: deleteTagApi,
		createBulk: async (items) => {
			const tags = await createTagsBulkApi(items);
			return tags.map(tag => ({ ...tag, usage_count: 0 } as TagWithUsage));
		},
		deleteBulk: (ids) => deleteTagsBulkApi(ids.map(Number))
	},

	csvFields: [
		{ key: 'name', header: '标签名称' },
		{ key: 'color', header: '颜色' },
		{ key: 'usage_count', header: '使用次数' },
		{ key: 'is_system', header: '类型', formatter: (v) => (v ? '系统' : '自定义') },
		{ key: 'is_active', header: '状态', formatter: (v) => (v ? '启用' : '禁用') },
		{ key: 'created_at', header: '创建时间', formatter: (v) => (v ? new Date(v).toLocaleString() : '') }
	],

	columns: [
		{
			key: 'name',
			title: '标签名称',
			value: (v) => v.name,
			sortable: true,
			class: 'w-[200px]',
			headerClass: 'w-[200px]'
		},
		{
			key: 'color',
			title: '颜色',
			sortable: true,
			renderComponent: TagColorCell,
			class: 'w-[180px]',
			headerClass: 'w-[180px]'
		},
		{
			key: 'usage_count',
			title: '使用次数',
			value: (v) => v.usage_count,
			sortable: true,
			class: 'w-[100px] text-right',
			headerClass: 'w-[100px] text-right'
		},
		{
			key: 'is_system',
			title: '类型',
			sortable: true,
			renderComponent: TagTypeCell,
			class: 'w-[120px]',
			headerClass: 'w-[120px]'
		},
		{
			key: 'is_active',
			title: '状态',
			sortable: true,
			renderComponent: TagStatusCell,
			class: 'w-[100px]',
			headerClass: 'w-[100px]'
		},
		{
			key: 'created_at',
			title: '创建时间',
			value: (v) => {
				if (!v.created_at) return '-';
				return new Date(v.created_at).toLocaleString();
			},
			sortable: true,
			class: 'w-[180px]',
			headerClass: 'w-[180px]'
		},
		{
			key: 'actions',
			title: '操作',
			sortable: false,
			renderComponent: TagActionsAdapter,
			sticky: 'right',
			class: 'w-[100px]',
			headerClass: 'w-[100px]'
		}
	],

	formComponent: TagFormDialog,

	deleteConfirmMessage: (tag) => {
		if (tag.is_system) {
			return `系统标签 "${tag.name}" 不允许删除`;
		}
		return `确定要删除标签 "${tag.name}" 吗？\n\n此标签当前被 ${tag.usage_count} 个商品使用。\n删除后将自动从相关商品中移除。\n\n此操作无法撤销！`;
	}
};
