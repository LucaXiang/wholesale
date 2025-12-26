<script lang="ts">
	import GenericFormDialog from "$lib/components/custom/generic-form-dialog.svelte";
	import { type Category, type CreateCategoryRequest } from "$lib/api/client";
	import { z } from "zod";
	import type { FormConfig } from "$lib/types/form";

	let {
		open = $bindable(false),
		initialData = null,
		isLoading = false,
		onSubmit
	} = $props<{
		open: boolean;
		initialData: Category | null;
		isLoading?: boolean;
		onSubmit: (data: CreateCategoryRequest) => Promise<void>;
	}>();

	const categorySchema = z.object({
		name: z.string().min(1, "名称不能为空").max(100, "名称过长"),
		description: z.string().optional(),
		is_active: z.boolean().default(true)
	});

	let config = $derived<FormConfig<z.infer<typeof categorySchema>>>({
		title: "分类",
		description: "请填写分类的详细信息。带 * 为必填项。",
		schema: categorySchema,
		defaultData: {
			name: "",
			description: "",
			is_active: true
		},
		tabs: [
			{
				id: "basic",
				label: "基本信息",
				fields: [
					{
						name: "name",
						label: "名称",
						type: "text",
						required: true,
						placeholder: "请输入分类名称"
					},
					{
						name: "description",
						label: "描述",
						type: "textarea",
						placeholder: "请输入描述 (可选)"
					},
					{
						name: "is_active",
						label: "启用状态",
						type: "switch"
					}
				]
			}
		]
	});

	async function handleSubmit(data: z.infer<typeof categorySchema>) {
		await onSubmit(data);
	}
</script>

<GenericFormDialog
	bind:open
	initialData={initialData}
	{isLoading}
	{config}
	onSubmit={handleSubmit}
/>
