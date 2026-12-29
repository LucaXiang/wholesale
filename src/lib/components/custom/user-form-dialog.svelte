<script lang="ts">
	import { type CreateUserRequest, type User, type UpdateUserRequest } from "#lib/api/client.ts";
	import { z } from "zod";
	import { NewPasswordSchema } from "#lib/api/schemas.ts";
	import GenericFormDialog from "./generic-form-dialog.svelte";
	import type { FormConfig } from "#lib/types/form.ts";

	let {
		open = $bindable(false),
		initialData = null,
		isLoading = false,
		onSubmit,
	}: {
		open: boolean;
		initialData: User | null;
		isLoading?: boolean;
		onSubmit: (data: CreateUserRequest | UpdateUserRequest) => Promise<void>;
	} = $props();

	// Schema for creation
	const createSchema = z.object({
		username: z.string().min(1, "用户名不能为空").max(100, "用户名过长"),
		password: NewPasswordSchema,
		permissions: z.array(z.string()).optional(),
	});

	// Schema for update - no password field
	const updateSchema = z.object({
		username: z.string().min(1, "用户名不能为空").max(100, "用户名过长"),
		permissions: z.array(z.string()).optional(),
	});

	const formConfig = $derived<
		FormConfig<z.infer<typeof createSchema> | z.infer<typeof updateSchema>>
	>({
		title: "用户",
		description: "请填写用户详细信息。创建时密码必填。",
		defaultData: {
			username: "",
			password: "",
			permissions: [],
		},
		schema: initialData ? updateSchema : createSchema,
		tabs: [
			{
				id: "basic",
				label: "基本信息",
				fields: [
					{
						name: "username",
						label: "用户名",
						required: true,
						placeholder: "请输入用户名",
						readonly: !!initialData, // Prevent changing username on edit if backend doesn't support it or for safety
					},
					// Password field only shown when creating
					...(initialData
						? []
						: [
								{
									name: "password",
									label: "密码",
									type: "password" as const,
									required: true,
									placeholder: "12 至 72 字节",
								},
							]),
					{
						name: "permissions",
						label: "权限",
						type: "permissions" as const,
						placeholder: "选择权限",
						description: "选择用户权限",
					},
				],
			},
		],
	});

	async function handleSubmit(data: z.infer<typeof createSchema> | z.infer<typeof updateSchema>) {
		const payload = {
			...data,
		};
		await onSubmit(payload);
	}
</script>

<GenericFormDialog
	bind:open
	{initialData}
	{isLoading}
	config={formConfig}
	onSubmit={handleSubmit}
/>
