<script lang="ts">
	import { type CreateCustomerRequest, type Customer } from "$lib/api/client";
	import { z } from "zod";
    import GenericFormDialog from "./generic-form-dialog.svelte";
    import type { FormConfig } from "$lib/types/form";

	let {
		open = $bindable(false),
		initialData = null,
		isLoading = false,
		onSubmit
	} = $props<{
		open: boolean;
		initialData: Customer | null;
		isLoading?: boolean;
		onSubmit: (data: CreateCustomerRequest) => Promise<void>;
	}>();

	const formConfig: FormConfig<CreateCustomerRequest> = {
        title: "客户",
        description: "请填写客户的详细信息。带 * 为必填项。",
        defaultData: {
            name: "",
            contact_person: "",
            phone: "",
            email: "",
            address: "",
            nif: "",
            postal_code: "",
            city: "",
            province: "",
            country: "",
            customer_group_id: null
        },
        schema: z.object({
            name: z.string().min(1, "名称不能为空").max(255, "名称过长"),
            nif: z.string().max(50, "税号过长").optional(),
            contact_person: z.string().max(255, "联系人过长").optional(),
            phone: z.string().max(50, "电话过长").optional(),
            email: z.union([z.string().email("邮箱格式不正确"), z.string().length(0)]).optional(),
            address: z.string().max(255, "地址过长").optional(),
            city: z.string().max(100, "城市过长").optional(),
            province: z.string().max(100, "省份过长").optional(),
            postal_code: z.string().max(20, "邮编过长").optional(),
            country: z.string().max(100, "国家过长").optional(),
            customer_group_id: z.union([z.number().int().positive(), z.null()]).optional()
        }),
        tabs: [
            {
                id: "basic",
                label: "基本信息",
                fields: [
                    { name: "name", label: "名称", required: true, placeholder: "请输入客户名称", className: "col-span-2" },
                    { name: "nif", label: "税号", placeholder: "请输入税号" },
                    { name: "contact_person", label: "联系人", placeholder: "请输入联系人姓名" },
                    { name: "phone", label: "电话", placeholder: "请输入联系电话" },
                    { name: "email", label: "邮箱", type: "email", placeholder: "请输入电子邮箱" },
                    { name: "customer_group_id", label: "客户组", type: "customer_group" as const, placeholder: "选择客户组（可选）", description: "为客户分配客户组" }
                ]
            },
            {
                id: "address",
                label: "地址信息",
                fields: [
                    { name: "address", label: "地址", placeholder: "请输入详细地址", className: "col-span-2" },
                    { name: "city", label: "城市", placeholder: "请输入城市" },
                    { name: "province", label: "省份", placeholder: "请输入省份" },
                    { name: "postal_code", label: "邮编", placeholder: "请输入邮政编码" },
                    { name: "country", label: "国家", placeholder: "请输入国家" }
                ]
            }
        ]
    };
</script>

<GenericFormDialog
    bind:open
    {initialData}
    {isLoading}
    config={formConfig}
    {onSubmit}
/>
