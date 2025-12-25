<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { page } from '$app/stores';
	import { goto } from '$app/navigation';
	import * as Card from "$lib/components/ui/card";
	import { Button } from "$lib/components/ui/button";
	import { Input } from "$lib/components/ui/input";
	import { Label } from "$lib/components/ui/label";
	import * as Dialog from "$lib/components/ui/dialog";
	import * as AlertDialog from "$lib/components/ui/alert-dialog";
	import * as Tabs from "$lib/components/ui/tabs";
	import { Plus, LoaderCircle, Trash2, FileDown } from "@lucide/svelte";
	import {
		getSuppliersApi,
		createSupplierApi,
		updateSupplierApi,
		deleteSupplierApi,
		deleteSuppliersBulkApi,
        createSuppliersBulkApi,
		type Supplier,
		type CreateSupplierRequest
	} from "$lib/api/client";
    import { toast } from "svelte-sonner";
    import DataTable from "$lib/components/custom/data-table/data-table.svelte";
    import DataTableCheckbox from "$lib/components/custom/data-table/table-checkbox-adapter.svelte";
    import DataTableHeaderCheckbox from "$lib/components/custom/data-table/table-header-checkbox-adapter.svelte";
    import SupplierActionsAdapter from "./actions-adapter/+page.svelte";
    import CsvImportMenu from "$lib/components/custom/csv-import-menu.svelte";
    import SupplierFormDialog from "$lib/components/custom/supplier-form-dialog.svelte";
    import { utils, writeFile } from "xlsx";
    import {
        loadPageConfig,
        savePageConfig,
        loadConfigFromURL,
        configToURLParams,
        mergeConfigs,
        type PageConfig
    } from "$lib/utils/page-config";

	// Page configuration key for localStorage
	const PAGE_KEY = 'suppliers';

	// Default configuration
	const defaultConfig: PageConfig = {
		page: 1,
		pageSize: 10,
		searchQuery: '',
		searchKey: 'all'
	};

	let suppliers = $state<Supplier[]>([]);
	let isLoading = $state(false);
    let selectedSuppliers = $state<string[]>([]);

    // Pagination & Search State (will be initialized from URL/localStorage)
    let currentPage = $state(1);
    let pageSize = $state(10);
    let totalItems = $state(0);
    let totalPages = $state(0);
    let searchKey = $state("all");
    let searchQuery = $state("");

	// Flag to prevent initial sync
	let initialized = $state(false);

	// Create/Edit Dialog State
	let isDialogOpen = $state(false);
	let isSaving = $state(false);
	let editingSupplier = $state<Supplier | null>(null);

	// Delete Dialog State
	let isDeleteDialogOpen = $state(false);
	let supplierToDelete = $state<Supplier | null>(null);
    let isDeleting = $state(false);
    let isBulkDeleting = $state(false);
    let isBulkDeleteDialogOpen = $state(false);

    // CSV Import Config
    const headerMap: Record<string, keyof CreateSupplierRequest> = {
        "供应商名称": "name",
        "联系人": "contact_person",
        "电话": "phone",
        "邮箱": "email",
        "地址": "address",
        "税号": "nif",
        "邮编": "postal_code",
        "城市": "city",
        "省份": "province",
        "国家": "country"
    };

    const templateData = [
        {
            "供应商名称": "示例供应商",
            "联系人": "张三",
            "电话": "13800138000",
            "邮箱": "zhangsan@example.com",
            "地址": "北京市朝阳区某某路1号",
            "税号": "123456789012345678",
            "邮编": "100000",
            "城市": "北京",
            "省份": "北京",
            "国家": "中国"
        },
        {
            "供应商名称": "华为终端有限公司",
            "联系人": "李四",
            "电话": "13900139000",
            "邮箱": "lisi@huawei.com",
            "地址": "广东省东莞市松山湖高新技术产业开发区",
            "税号": "91441900MA4UTJXXXX",
            "邮编": "523808",
            "城市": "东莞",
            "省份": "广东",
            "国家": "中国"
        },
        {
            "供应商名称": "上海联强国际贸易有限公司",
            "联系人": "王五",
            "电话": "021-62000000",
            "邮箱": "wangwu@synnex.com",
            "地址": "上海市长宁区天山西路567号",
            "税号": "9131000060738XXXX",
            "邮编": "200335",
            "城市": "上海",
            "省份": "上海",
            "国家": "中国"
        },
        {
            "供应商名称": "顺丰速运",
            "联系人": "客服",
            "电话": "95338",
            "邮箱": "service@sf-express.com",
            "地址": "广东省深圳市南山区软件产业基地",
            "税号": "9144030075561XXXX",
            "邮编": "518000",
            "城市": "深圳",
            "省份": "广东",
            "国家": "中国"
        },
        {
            "供应商名称": "广州市白云区潮流服装批发行",
            "联系人": "陈六",
            "电话": "13700137000",
            "邮箱": "chenliu@fashion.com",
            "地址": "广东省广州市白云区石井大道123号",
            "税号": "92440111MA5CXXXX",
            "邮编": "510000",
            "城市": "广州",
            "省份": "广东",
            "国家": "中国"
        },
        {
            "供应商名称": "联想（北京）有限公司",
            "联系人": "赵七",
            "电话": "010-62988888",
            "邮箱": "zhaoqi@lenovo.com",
            "地址": "北京市海淀区上地西路6号",
            "税号": "9111000070000XXXX",
            "邮编": "100085",
            "城市": "北京",
            "省份": "北京",
            "国家": "中国"
        },
        {
            "供应商名称": "青岛海尔股份有限公司",
            "联系人": "孙八",
            "电话": "4006999999",
            "邮箱": "sunba@haier.com",
            "地址": "山东省青岛市海尔工业园",
            "税号": "913702001635XXXX",
            "邮编": "266101",
            "城市": "青岛",
            "省份": "山东",
            "国家": "中国"
        },
        {
            "供应商名称": "四川海底捞餐饮股份有限公司",
            "联系人": "周九",
            "电话": "028-88888888",
            "邮箱": "zhoujiu@haidilao.com",
            "地址": "四川省成都市简阳市雄州大道南段",
            "税号": "915101007274XXXX",
            "邮编": "641400",
            "城市": "成都",
            "省份": "四川",
            "国家": "中国"
        },
        {
            "供应商名称": "贵州茅台酒股份有限公司",
            "联系人": "吴十",
            "电话": "0851-22386000",
            "邮箱": "wushi@moutai.com",
            "地址": "贵州省仁怀市茅台镇",
            "税号": "915200007143XXXX",
            "邮编": "564501",
            "城市": "遵义",
            "省份": "贵州",
            "国家": "中国"
        },
        {
            "供应商名称": "比亚迪股份有限公司",
            "联系人": "郑十一",
            "电话": "0755-89888888",
            "邮箱": "zheng11@byd.com",
            "地址": "广东省深圳市坪山区比亚迪路3009号",
            "税号": "914403001923XXXX",
            "邮编": "518118",
            "城市": "深圳",
            "省份": "广东",
            "国家": "中国"
        },
        {
            "供应商名称": "京东世纪贸易有限公司",
            "联系人": "刘十二",
            "电话": "4006065500",
            "邮箱": "liu12@jd.com",
            "地址": "北京市亦庄经济技术开发区科创十一街18号",
            "税号": "911103026605XXXX",
            "邮编": "100176",
            "城市": "北京",
            "省份": "北京",
            "国家": "中国"
        },
        {
            "供应商名称": "农夫山泉股份有限公司",
            "联系人": "钱十三",
            "电话": "0571-87631800",
            "邮箱": "qian13@nongfu.com",
            "地址": "浙江省杭州市西湖区葛衙庄181号",
            "税号": "913300001430XXXX",
            "邮编": "310024",
            "城市": "杭州",
            "省份": "浙江",
            "国家": "中国"
        },
        {
            "供应商名称": "小米科技有限责任公司",
            "联系人": "雷总",
            "电话": "010-60606666",
            "邮箱": "lei@xiaomi.com",
            "地址": "北京市海淀区清河中街68号华润五彩城",
            "税号": "911101085513XXXX",
            "邮编": "100085",
            "城市": "北京",
            "省份": "北京",
            "国家": "中国"
        },
        {
            "供应商名称": "美的集团股份有限公司",
            "联系人": "何总",
            "电话": "0757-26666666",
            "邮箱": "he@midea.com",
            "地址": "广东省佛山市顺德区北滘镇美的大道6号",
            "税号": "914406007224XXXX",
            "邮编": "528311",
            "城市": "佛山",
            "省份": "广东",
            "国家": "中国"
        }
    ];

    async function handleImport(data: any[]) {
        try {
            isLoading = true;
            const suppliers: CreateSupplierRequest[] = data.map((row, index) => {
                const supplier: any = {};
                for (const [cnKey, value] of Object.entries(row)) {
                    const enKey = headerMap[cnKey];
                    if (enKey) {
                        const strValue = String(value || "").trim();
                        
                        // Validation
                        if (enKey === 'name' && strValue.length > 255) throw new Error(`第 ${index + 1} 行: 供应商名称过长 (最大 255 字符)`);
                        if (enKey === 'contact_person' && strValue.length > 255) throw new Error(`第 ${index + 1} 行: 联系人名称过长 (最大 255 字符)`);
                        if (enKey === 'email' && strValue.length > 255) throw new Error(`第 ${index + 1} 行: 邮箱过长 (最大 255 字符)`);
                        if (enKey === 'phone' && strValue.length > 50) throw new Error(`第 ${index + 1} 行: 电话过长 (最大 50 字符)`);
                        if (enKey === 'nif' && strValue.length > 50) throw new Error(`第 ${index + 1} 行: 税号过长 (最大 50 字符)`);
                        if (enKey === 'postal_code' && strValue.length > 20) throw new Error(`第 ${index + 1} 行: 邮编过长 (最大 20 字符)`);
                        if (['city', 'province', 'country'].includes(enKey) && strValue.length > 100) {
                            throw new Error(`第 ${index + 1} 行: 城市/省份/国家名称过长 (最大 100 字符)`);
                        }

                        supplier[enKey] = strValue; 
                    }
                }
                if (!supplier.name) throw new Error(`第 ${index + 1} 行: 缺少'供应商名称'`);
                return supplier;
            });

            if (suppliers.length === 0) {
                toast.warning("没有可导入的数据");
                return;
            }

            await createSuppliersBulkApi(suppliers);
            toast.success(`成功导入 ${suppliers.length} 条数据`);
            loadSuppliers();
        } catch (error) {
            console.error("Import error:", error);
            // Handle ApiError with specific message
            if (error instanceof Error) {
                toast.error(error.message);
            } else {
                toast.error("导入失败");
            }
        } finally {
            isLoading = false;
        }
    }

    // Define columns
    const columns = [
        {
            key: "id", // Use ID for selection key
            title: "",
            sortable: false,
            renderComponent: DataTableCheckbox,
            headerComponent: DataTableHeaderCheckbox,
            headerClass: "w-[50px]",
            class: "w-[50px]",
        },
        {
            key: "name",
            title: "名称",
            value: (v: Supplier) => v.name,
            sortable: true,
        },
				{
					key: "nif",
					title: "税号",
					value: (v: Supplier) => v.nif || '-',
					sortable: true,
				},
        {
            key: "contact_person",
            title: "联系人",
            value: (v: Supplier) => v.contact_person || '-',
            sortable: true,
        },
        {
            key: "phone",
            title: "电话",
            value: (v: Supplier) => v.phone || '-',
            sortable: true,
        },
        {
            key: "email",
            title: "邮箱",
            value: (v: Supplier) => v.email || '-',
            sortable: true,
        },
        {
            key: "address",
            title: "地址",
            value: (v: Supplier) => v.address || '-',
            sortable: true,
        },
        {
            key: "actions",
            title: "操作",
            sortable: false,
            renderComponent: SupplierActionsAdapter,
        }
    ];
    
    let suppliersWithActions = $derived(suppliers.map(s => ({
        ...s,
        onEdit: () => openEditDialog(s),
        onDelete: () => openDeleteDialog(s),
        onView: () => handleView(s)
    })));

    function handleView(supplier: Supplier) {
        toast.info(`查看供应商: ${supplier.name}`);
        // Implement view logic here
    }

	async function loadSuppliers() {
		isLoading = true;
		try {
			const res = await getSuppliersApi({
                page: currentPage,
                pageSize,
                search: searchQuery,
                searchKey
            });
            suppliers = res.items;
            totalItems = res.total;
		} catch (error) {
			console.error(error);
            toast.error("加载供应商失败");
		} finally {
			isLoading = false;
		}
	}

    function handleSearch(query: string) {
        searchQuery = query;
        currentPage = 1;
        loadSuppliers();
    }

    function handlePaginationChange(p: number, s: number) {
        currentPage = p;
        pageSize = s;
        loadSuppliers();
    }

	function openCreateDialog() {
		editingSupplier = null;
		isDialogOpen = true;
	}

	function openEditDialog(supplier: Supplier) {
		editingSupplier = supplier;
		isDialogOpen = true;
	}

	async function handleSave(data: CreateSupplierRequest) {
		isSaving = true;
		try {
			if (editingSupplier) {
				await updateSupplierApi(editingSupplier.id, data);
				toast.success("供应商更新成功");
			} else {
				await createSupplierApi(data);
				toast.success("供应商创建成功");
			}
			isDialogOpen = false;
			loadSuppliers();
		} catch (error) {
			console.error(error);
			toast.error("保存失败: " + (error as any).message);
		} finally {
			isSaving = false;
		}
	}

	function openDeleteDialog(supplier: Supplier) {
		supplierToDelete = supplier;
		isDeleteDialogOpen = true;
	}

	async function handleDelete() {
		if (!supplierToDelete) return;
        isDeleting = true;
		try {
			await deleteSupplierApi(supplierToDelete.id);
			toast.success("供应商删除成功");
			isDeleteDialogOpen = false;
			loadSuppliers();
		} catch (error) {
			console.error(error);
			toast.error("删除失败: " + (error as any).message);
		} finally {
            isDeleting = false;
        }
	}

    async function handleBulkDelete() {
        if (selectedSuppliers.length === 0) return;
        isBulkDeleting = true;
        try {
            await deleteSuppliersBulkApi(selectedSuppliers.map(Number));
            toast.success(`成功删除 ${selectedSuppliers.length} 个供应商`);
            selectedSuppliers = [];
            isBulkDeleteDialogOpen = false;
            loadSuppliers();
        } catch (error) {
            console.error(error);
            toast.error("批量删除失败: " + (error as any).message);
        } finally {
            isBulkDeleting = false;
        }
    }

    function handleExport() {
        if (selectedSuppliers.length === 0) return;
        
        // Ensure ID comparison handles both string and number types
        const dataToExport = suppliers
            .filter(s => selectedSuppliers.some(id => String(id) === String(s.id)))
            .map(s => ({
                "名称": s.name,
                "联系人": s.contact_person,
                "电话": s.phone,
                "邮箱": s.email,
                "地址": s.address,
                "税号": s.nif,
                "邮编": s.postal_code,
                "城市": s.city,
                "省份": s.province,
                "国家": s.country
            }));

        if (dataToExport.length === 0) {
            toast.error("没有可导出的数据");
            return;
        }

        const ws = utils.json_to_sheet(dataToExport);
        const wb = utils.book_new();
        utils.book_append_sheet(wb, ws, "供应商");
        writeFile(wb, "供应商导出.csv", { bookType: "csv" });
        toast.success(`成功导出 ${dataToExport.length} 条数据`);
    }

	// Initialize configuration from URL or localStorage
	function initializeConfig() {
		const urlConfig = loadConfigFromURL($page.url.searchParams);
		const cachedConfig = loadPageConfig(PAGE_KEY);
		const config = mergeConfigs(urlConfig, cachedConfig, defaultConfig);

		// Apply configuration to state
		currentPage = config.page ?? 1;
		pageSize = config.pageSize ?? 10;
		searchQuery = config.searchQuery ?? '';
		searchKey = config.searchKey ?? 'all';

		initialized = true;
	}

	// Sync state to URL and localStorage
	function syncConfig() {
		if (!initialized) return;

		const config: PageConfig = {
			page: currentPage,
			pageSize,
			searchQuery,
			searchKey
		};

		// Save to localStorage
		savePageConfig(PAGE_KEY, config);

		// Update URL (use untrack to avoid triggering $effect)
		const params = configToURLParams(config);
		const action = untrack(() => $page.url.searchParams.get('action'));
		if (action) params.set('action', action); // Preserve action parameter

		const newUrl = params.toString() ? `/app/suppliers?${params.toString()}` : '/app/suppliers';
		goto(newUrl, { replaceState: true, noScroll: true, keepFocus: true });
	}

	// Watch state changes and sync to URL/localStorage
	$effect(() => {
		// Watch these values
		currentPage;
		pageSize;
		searchQuery;
		searchKey;

		// Sync after initialization
		syncConfig();
	});

	// Sync dialog state to URL (watch dialog state changes)
	$effect(() => {
		// Use untrack to read current URL without creating dependency
		const currentAction = untrack(() => $page.url.searchParams.get('action'));
		const shouldHaveAction = isDialogOpen;
		const hasAction = currentAction === 'create';

		// Only update URL if state is inconsistent
		if (shouldHaveAction && !hasAction) {
			// Add action parameter
			const config: PageConfig = {
				page: currentPage,
				pageSize,
				searchQuery,
				searchKey
			};
			const params = configToURLParams(config);
			params.set('action', 'create');
			const newUrl = `/app/suppliers?${params.toString()}`;
			goto(newUrl, { replaceState: true, noScroll: true, keepFocus: true });
		} else if (!shouldHaveAction && hasAction) {
			// Remove action parameter
			const config: PageConfig = {
				page: currentPage,
				pageSize,
				searchQuery,
				searchKey
			};
			const params = configToURLParams(config);
			const newUrl = params.toString() ? `/app/suppliers?${params.toString()}` : '/app/suppliers';
			goto(newUrl, { replaceState: true, noScroll: true, keepFocus: true });
		}
	});

	onMount(() => {
		initializeConfig();
		
		// Check for action param on mount only
		const action = $page.url.searchParams.get('action');
		if (action === 'create') {
			isDialogOpen = true;
			editingSupplier = null;
		}

		loadSuppliers();
	});
</script>

<div class="flex flex-col gap-4 p-4 md:p-8">
	<div class="flex items-center justify-between">
		<div>
			<h1 class="text-2xl font-bold tracking-tight">供应商管理</h1>
			<p class="text-muted-foreground">管理所有的供应商信息</p>
		</div>
        <div class="flex items-center gap-2">  
            <Button onclick={openCreateDialog}>
                <Plus class="mr-2 h-4 w-4" /> 新增供应商
            </Button>
						<CsvImportMenu 
                {templateData} 
                fileName="供应商导入模板" 
                onImport={handleImport} 
            />
        </div>
	</div>

	<Card.Card>
		<Card.CardHeader>
			<div class="flex items-center justify-between">
				<Card.CardTitle>
                    供应商列表
                    {#if selectedSuppliers.length > 0}
                        <span class="ml-2 text-sm font-normal text-muted-foreground">
                            (已选 {selectedSuppliers.length} 项)
                        </span>
                    {/if}
                </Card.CardTitle>
                {#if selectedSuppliers.length > 0}
                    <div class="flex gap-2">
                        <Button variant="outline" size="sm" onclick={handleExport}>
                            <FileDown class="mr-2 h-4 w-4" /> 导出
                        </Button>
                        <Button variant="destructive" size="sm" onclick={() => isBulkDeleteDialogOpen = true}>
                            <Trash2 class="mr-2 h-4 w-4" /> 批量删除
                        </Button>
                    </div>
                {/if}
			</div>
		</Card.CardHeader>
		<Card.CardContent>
            <DataTable
                data={suppliersWithActions}
                columns={columns}
                bind:searchKey
                placeholder="搜索供应商..."
                isLoading={isLoading}
                bind:selected={selectedSuppliers}
                manualPagination={true}
                totalCount={totalItems}
                bind:page={currentPage}
                bind:pageSize
                onSearch={handleSearch}
                onPaginationChange={handlePaginationChange}
            />
		</Card.CardContent>
	</Card.Card>
</div>


<SupplierFormDialog
	bind:open={isDialogOpen}
	initialData={editingSupplier}
	isLoading={isSaving}
	onSubmit={handleSave}
/>

<AlertDialog.Root bind:open={isDeleteDialogOpen}>
	<AlertDialog.Content>
		<AlertDialog.Header>
			<AlertDialog.Title>确认删除?</AlertDialog.Title>
			<AlertDialog.Description>
				您确定要删除供应商 "{supplierToDelete?.name}" 吗? 此操作无法撤销。
			</AlertDialog.Description>
		</AlertDialog.Header>
		<AlertDialog.Footer>
			<AlertDialog.Cancel>取消</AlertDialog.Cancel>
			<AlertDialog.Action onclick={handleDelete} class="bg-destructive text-destructive-foreground hover:bg-destructive/90" disabled={isDeleting}>
                {#if isDeleting}
                    <LoaderCircle class="mr-2 h-4 w-4 animate-spin" />
                {/if}
                删除
            </AlertDialog.Action>
		</AlertDialog.Footer>
	</AlertDialog.Content>
</AlertDialog.Root>

<AlertDialog.Root bind:open={isBulkDeleteDialogOpen}>
	<AlertDialog.Content>
		<AlertDialog.Header>
			<AlertDialog.Title>确认批量删除?</AlertDialog.Title>
			<AlertDialog.Description>
				您确定要删除选中的 {selectedSuppliers.length} 个供应商吗? 此操作无法撤销。
			</AlertDialog.Description>
		</AlertDialog.Header>
		<AlertDialog.Footer>
			<AlertDialog.Cancel>取消</AlertDialog.Cancel>
			<AlertDialog.Action onclick={handleBulkDelete} class="bg-destructive text-destructive-foreground hover:bg-destructive/90" disabled={isBulkDeleting}>
                {#if isBulkDeleting}
                    <LoaderCircle class="mr-2 h-4 w-4 animate-spin" />
                {/if}
                确认删除
            </AlertDialog.Action>
		</AlertDialog.Footer>
	</AlertDialog.Content>
</AlertDialog.Root>
