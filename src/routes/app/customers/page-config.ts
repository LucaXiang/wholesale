import CustomerFormDialog from "$lib/components/custom/customer-form-dialog.svelte";
import CustomerActionsAdapter from "./actions-adapter/+page.svelte";
import {
    getCustomersApi,
    createCustomerApi,
    updateCustomerApi,
    deleteCustomerApi,
    type Customer,
    type CreateCustomerRequest,
} from "$lib/api/client";
import type { CrudPageConfig } from "$lib/types/crud-page";

/**
 * Customers CRUD page configuration
 */
export const customersConfig: CrudPageConfig<Customer, CreateCustomerRequest> = {
    pageKey: "customers",
    title: "客户",
    description: "管理所有的客户信息",

    apis: {
        list: async (params) => {
            // Current API returns all customers, do client-side pagination
            const allCustomers = await getCustomersApi();

            // Client-side filtering
            let filtered = allCustomers;
            if (params.search) {
                const q = params.search.toLowerCase();
                filtered = allCustomers.filter(
                    (c) =>
                        c.name.toLowerCase().includes(q) ||
                        (c.contact_person && c.contact_person.toLowerCase().includes(q)) ||
                        (c.phone && c.phone.toLowerCase().includes(q)) ||
                        (c.email && c.email.toLowerCase().includes(q))
                );
            }

            // Client-side pagination
            const total = filtered.length;
            const start = (params.page - 1) * params.pageSize;
            const end = start + params.pageSize;
            const items = filtered.slice(start, end);

            return { items, total };
        },
        create: createCustomerApi,
        update: updateCustomerApi,
        delete: deleteCustomerApi,
    },

    columns: [
        {
            key: "name",
            title: "客户名称",
            value: (v) => v.name,
            sortable: true,
            class: "w-[200px]",
            headerClass: "w-[200px]",
        },
        {
            key: "contact_person",
            title: "联系人",
            value: (v) => v.contact_person || "-",
            sortable: true,
        },
        {
            key: "phone",
            title: "电话",
            value: (v) => v.phone || "-",
            sortable: true,
        },
        {
            key: "email",
            title: "邮箱",
            value: (v) => v.email || "-",
            sortable: true,
        },
        {
            key: "is_active",
            title: "状态",
            value: (v) => (v.is_active ? "启用" : "禁用"),
            sortable: true,
            class: "w-[100px]",
            headerClass: "w-[100px]",
        },
        {
            key: "created_at",
            title: "创建时间",
            value: (v) => {
                if (!v.created_at) return "-";
                return new Date(v.created_at).toLocaleString();
            },
            sortable: true,
            class: "w-[180px]",
            headerClass: "w-[180px]",
        },
        {
            key: "actions",
            title: "操作",
            sortable: false,
            renderComponent: CustomerActionsAdapter,
            sticky: "right",
            class: "w-[100px]",
            headerClass: "w-[100px]",
        },
    ],

    csvFields: [
        { key: "name", header: "客户名称", required: true, maxLength: 255 },
        { key: "contact_person", header: "联系人", maxLength: 255 },
        { key: "phone", header: "电话", maxLength: 50 },
        { key: "email", header: "邮箱", maxLength: 255 },
        { key: "address", header: "地址" },
        { key: "nif", header: "税号", maxLength: 50 },
        { key: "postal_code", header: "邮编", maxLength: 20 },
        { key: "city", header: "城市", maxLength: 100 },
        { key: "province", header: "省份", maxLength: 100 },
        { key: "country", header: "国家", maxLength: 100 },
        { key: "is_active", header: "状态", type: "boolean" },
    ],

    templateData: [
        {
            客户名称: "示例客户",
            联系人: "张三",
            电话: "13800138000",
            邮箱: "zhangsan@example.com",
            地址: "北京市朝阳区某某路1号",
            税号: "123456789012345678",
            邮编: "100000",
            城市: "北京",
            省份: "北京",
            国家: "中国",
            状态: true,
        },
    ],

    exportName: "客户导出",
    formComponent: CustomerFormDialog,
};
