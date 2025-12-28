import type { CrudPageConfig } from "$lib/types/crud-page";
import type { CreateUserRequest, UpdateUserRequest, User } from "$lib/api/client";
import { getUsersApi, createUserApi, updateUserApi, deleteUserApi, deleteUsersBulkApi } from "$lib/api/client";
import { UserSchema } from "$lib/api/schemas";
import UserFormDialog from "$lib/components/custom/user-form-dialog.svelte";
import UserActionsAdapter from "./actions-adapter/+page.svelte";

export const usersPageConfig: CrudPageConfig<User, CreateUserRequest | UpdateUserRequest> = {
    pageKey: "users",
    title: "用户管理",
    description: "管理系统用户，包括创建、更新和删除用户",
    
    // API Hooks
    apis: {
        list: async (params) => {
            const res = await getUsersApi({
                page: params.page,
                pageSize: params.pageSize,
                search: params.search,
                searchKey: params.searchKey,
                sortBy: params.sortBy,
                sortOrder: params.sortOrder,
            });
            return {
                items: res.items,
                total: res.total,
            };
        },
        create: (data) => {
            const req = { ...data } as any;
            if (typeof req.permissions === 'string') {
                req.permissions = req.permissions.split(',').map((p: string) => p.trim());
            }
            return createUserApi(req as CreateUserRequest);
        },
        update: (id, data) => {
            const req = { ...data } as any;
            if (typeof req.permissions === 'string') {
                req.permissions = req.permissions.split(',').map((p: string) => p.trim());
            }
            return updateUserApi(id, req as UpdateUserRequest);
        },
        delete: deleteUserApi,
        deleteBulk: deleteUsersBulkApi,
    },

    deleteConfirmMessage: (item) => `确定要删除用户 "${item.username}" 吗？此操作不可撤销。`,
    bulkDeleteConfirmMessage: (count) => `确定要删除选中的 ${count} 个用户吗？此操作不可撤销。`,

    // Form Component
    formComponent: UserFormDialog,

    // Table Columns
    columns: [
        {
            key: "id",
            title: "ID",
            sortable: true
        },
        {
            key: "username",
            title: "用户名",
            sortable: true,
        },
        {
            key: "created_at",
            title: "创建时间",
            sortable: true,
            value: (item) => new Date(item.created_at).toLocaleString()
        },
        {
            key: "updated_at",
            title: "更新时间",
            sortable: true,
            value: (item) => new Date(item.updated_at).toLocaleString()
        },
        {
            key: "actions",
            title: "操作",
            sortable: false,
            renderComponent: UserActionsAdapter,
            sticky: "right",
            class: "w-[120px]",
            headerClass: "w-[120px]",
        }
    ],

    // CSV Import/Export Configuration
    csvFields: [
        { key: "username", header: "用户名", required: true },
        { key: "permissions", header: "权限" }
    ],
    templateData: [
        { username: "user1", permissions: "users:read" },
        { username: "admin", permissions: "*" }
    ],
    exportName: "users"
};
