<script lang="ts">
	import GenericFormDialog from "#lib/components/custom/generic-form-dialog.svelte";
	import { type TagWithUsage, type CreateTagRequest } from "#lib/api/client.ts";
	import { z } from "zod";
	import type { FormConfig } from "#lib/types/form.ts";

	let {
		open = $bindable(false),
		initialData = null,
		isLoading = false,
		onSubmit,
	}: {
		open: boolean;
		initialData: TagWithUsage | null;
		isLoading?: boolean;
		onSubmit: (data: CreateTagRequest) => Promise<void>;
	} = $props();

	const tagSchema = z.object({
		name: z.string().min(1, "标签名称不能为空").max(50, "标签名称过长"),
		color: z.string().regex(/^#[0-9A-Fa-f]{6}$/, "颜色必须是十六进制格式 #RRGGBB"),
		is_active: z.boolean().default(true),
	});

	let config = $derived<FormConfig<z.infer<typeof tagSchema>>>({
		title: "标签",
		description: initialData?.is_system
			? "系统标签只能修改状态，名称和颜色不可更改"
			: "请填写标签的详细信息。带 * 为必填项。",
		schema: tagSchema,
		defaultData: {
			name: "",
			color: "#3B82F6",
			is_active: true,
		},
		tabs: [
			{
				id: "basic",
				label: "基本信息",
				fields: [
					{
						name: "name",
						label: "标签名称",
						type: "text",
						required: true,
						placeholder: "请输入标签名称（如：促销、热销）",
						disabled: initialData?.is_system || false,
						description: initialData?.is_system
							? "⚠️ 系统标签名称不可修改"
							: "标签名称将在商品列表中显示",
					},
					{
						name: "color",
						label: "显示颜色",
						type: "color",
						required: true,
						description: initialData?.is_system
							? "⚠️ 系统标签颜色不可修改"
							: "选择标签的显示颜色（十六进制格式，如 #3B82F6）",
						disabled: initialData?.is_system || false,
					},
					{
						name: "is_active",
						label: "启用状态",
						type: "switch",
						description: "禁用后该标签将不会在标签选择器中显示",
					},
				],
			},
		],
	});

	async function handleSubmit(data: z.infer<typeof tagSchema>) {
		await onSubmit(data);
	}
</script>

<GenericFormDialog bind:open {initialData} {isLoading} {config} onSubmit={handleSubmit} />
