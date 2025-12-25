<script lang="ts">
	import { onMount } from 'svelte';
	import * as Card from "$lib/components/ui/card";
	import { Button } from "$lib/components/ui/button";
	import { Input } from "$lib/components/ui/input";
	import { Label } from "$lib/components/ui/label";
	import * as Dialog from "$lib/components/ui/dialog";
	import * as AlertDialog from "$lib/components/ui/alert-dialog";
	import { Plus, Pencil, Trash2, Search, Loader2 } from "@lucide/svelte";
	import {
		getProductsApi,
		createProductApi,
		updateProductApi,
		deleteProductApi,
        getSuppliersApi,
		type Product,
        type Supplier,
		type CreateProductRequest
	} from "$lib/api/client";
    import { toast } from "svelte-sonner";

	let products = $state<Product[]>([]);
    let suppliers = $state<Supplier[]>([]);
	let isLoading = $state(false);
	let searchQuery = $state("");

	// Create/Edit Dialog State
	let isDialogOpen = $state(false);
	let isSaving = $state(false);
	let editingProduct = $state<Product | null>(null);
	let formData = $state<CreateProductRequest>({
		supplier_id: 0,
		name: "",
		sku: "",
		description: "",
		tax_rate: 0,
		price: 0,
		stock_quantity: 0,
		category: ""
	});

	// Delete Dialog State
	let isDeleteDialogOpen = $state(false);
	let productToDelete = $state<Product | null>(null);
    let isDeleting = $state(false);

	async function loadData() {
		isLoading = true;
		try {
            const [productsData, suppliersRes] = await Promise.all([
                getProductsApi(),
                getSuppliersApi({ page: 1, pageSize: 1000 })
            ]);
			products = productsData;
            suppliers = suppliersRes.items;
		} catch (error) {
			console.error(error);
            toast.error("加载数据失败");
		} finally {
			isLoading = false;
		}
	}

	function openCreateDialog() {
		editingProduct = null;
		formData = {
			supplier_id: suppliers.length > 0 ? suppliers[0].id : 0,
			name: "",
			sku: "",
			description: "",
			tax_rate: 0,
			price: 0,
			stock_quantity: 0,
			category: ""
		};
		isDialogOpen = true;
	}

	function openEditDialog(product: Product) {
		editingProduct = product;
		formData = {
			supplier_id: product.supplier_id,
			name: product.name,
			sku: product.sku,
			description: product.description || "",
			tax_rate: product.tax_rate,
			price: product.price,
			stock_quantity: product.stock_quantity,
			category: product.category || ""
		};
		isDialogOpen = true;
	}

	async function handleSave() {
        if (!formData.name) {
            toast.error("商品名称不能为空");
            return;
        }
        if (!formData.sku) {
            toast.error("SKU不能为空");
            return;
        }
        if (formData.supplier_id === 0) {
            toast.error("请选择供应商");
            return;
        }

		isSaving = true;
		try {
			if (editingProduct) {
				await updateProductApi(editingProduct.id, {
                    supplier_id: formData.supplier_id,
                    name: formData.name,
                    description: formData.description,
                    tax_rate: formData.tax_rate,
                    price: formData.price,
                    category: formData.category
                });
				toast.success("商品更新成功");
			} else {
				await createProductApi(formData);
				toast.success("商品创建成功");
			}
			isDialogOpen = false;
			loadData();
		} catch (error) {
			console.error(error);
			toast.error("保存失败: " + (error as any).message);
		} finally {
			isSaving = false;
		}
	}

	function openDeleteDialog(product: Product) {
		productToDelete = product;
		isDeleteDialogOpen = true;
	}

	async function handleDelete() {
		if (!productToDelete) return;
        isDeleting = true;
		try {
			await deleteProductApi(productToDelete.id);
			toast.success("商品删除成功");
			isDeleteDialogOpen = false;
			loadData();
		} catch (error) {
			console.error(error);
			toast.error("删除失败: " + (error as any).message);
		} finally {
            isDeleting = false;
        }
	}

    function getSupplierName(id: number) {
        return suppliers.find(s => s.id === id)?.name || `未知供应商(${id})`;
    }

	onMount(() => {
		loadData();
	});

	let filteredProducts = $derived(
		products.filter(p => 
			p.name.toLowerCase().includes(searchQuery.toLowerCase()) ||
			p.sku.toLowerCase().includes(searchQuery.toLowerCase()) ||
            (p.category && p.category.toLowerCase().includes(searchQuery.toLowerCase()))
		)
	);
</script>

<div class="flex flex-col gap-4 p-4 md:p-8">
	<div class="flex items-center justify-between">
		<div>
			<h1 class="text-2xl font-bold tracking-tight">商品管理</h1>
			<p class="text-muted-foreground">管理所有的商品信息</p>
		</div>
		<Button onclick={openCreateDialog}>
			<Plus class="mr-2 h-4 w-4" /> 新增商品
		</Button>
	</div>

	<Card.Card>
		<Card.CardHeader>
			<div class="flex items-center justify-between">
				<Card.CardTitle>商品列表</Card.CardTitle>
                <div class="relative w-64">
                    <Search class="absolute left-2 top-2.5 h-4 w-4 text-muted-foreground" />
                    <Input placeholder="搜索商品(名称/SKU/分类)..." class="pl-8" bind:value={searchQuery} />
                </div>
			</div>
		</Card.CardHeader>
		<Card.CardContent>
			{#if isLoading}
				<div class="flex justify-center p-8">
					<Loader2 class="h-8 w-8 animate-spin" />
				</div>
			{:else if filteredProducts.length === 0}
				<div class="text-center p-8 text-muted-foreground">
					暂无数据
				</div>
			{:else}
				<div class="rounded-md border">
					<table class="w-full text-sm">
						<thead class="bg-muted/50">
							<tr class="border-b transition-colors hover:bg-muted/50 data-[state=selected]:bg-muted">
								<th class="h-12 px-4 text-left align-middle font-medium text-muted-foreground">SKU</th>
								<th class="h-12 px-4 text-left align-middle font-medium text-muted-foreground">名称</th>
                                <th class="h-12 px-4 text-left align-middle font-medium text-muted-foreground">分类</th>
								<th class="h-12 px-4 text-left align-middle font-medium text-muted-foreground">供应商</th>
								<th class="h-12 px-4 text-right align-middle font-medium text-muted-foreground">价格</th>
								<th class="h-12 px-4 text-right align-middle font-medium text-muted-foreground">库存</th>
								<th class="h-12 px-4 text-right align-middle font-medium text-muted-foreground">操作</th>
							</tr>
						</thead>
						<tbody>
							{#each filteredProducts as product}
								<tr class="border-b transition-colors hover:bg-muted/50 data-[state=selected]:bg-muted">
									<td class="p-4 align-middle">{product.sku}</td>
									<td class="p-4 align-middle font-medium">{product.name}</td>
                                    <td class="p-4 align-middle">{product.category || '-'}</td>
									<td class="p-4 align-middle">{getSupplierName(product.supplier_id)}</td>
									<td class="p-4 align-middle text-right">¥{product.price.toFixed(2)}</td>
									<td class="p-4 align-middle text-right">{product.stock_quantity}</td>
									<td class="p-4 align-middle text-right">
										<Button variant="ghost" size="icon" onclick={() => openEditDialog(product)}>
											<Pencil class="h-4 w-4" />
										</Button>
										<Button variant="ghost" size="icon" class="text-destructive hover:text-destructive" onclick={() => openDeleteDialog(product)}>
											<Trash2 class="h-4 w-4" />
										</Button>
									</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			{/if}
		</Card.CardContent>
	</Card.Card>
</div>

<Dialog.Dialog bind:open={isDialogOpen}>
	<Dialog.DialogContent class="sm:max-w-150">
		<Dialog.DialogHeader>
			<Dialog.DialogTitle>{editingProduct ? '编辑商品' : '新增商品'}</Dialog.DialogTitle>
			<Dialog.DialogDescription>
				请填写商品的详细信息。
			</Dialog.DialogDescription>
		</Dialog.DialogHeader>
		<div class="grid gap-4 py-4">
			<div class="grid grid-cols-4 items-center gap-4">
				<Label for="sku" class="text-right">SKU *</Label>
				<Input id="sku" bind:value={formData.sku} class="col-span-3" />
			</div>
			<div class="grid grid-cols-4 items-center gap-4">
				<Label for="name" class="text-right">名称 *</Label>
				<Input id="name" bind:value={formData.name} class="col-span-3" />
			</div>
            <div class="grid grid-cols-4 items-center gap-4">
				<Label for="category" class="text-right">分类</Label>
				<Input id="category" bind:value={formData.category} class="col-span-3" />
			</div>
            <div class="grid grid-cols-4 items-center gap-4">
				<Label for="supplier" class="text-right">供应商 *</Label>
                <div class="col-span-3">
                    <select 
                        id="supplier" 
                        bind:value={formData.supplier_id}
                        class="flex h-10 w-full rounded-md border border-input bg-background px-3 py-2 text-sm ring-offset-background file:border-0 file:bg-transparent file:text-sm file:font-medium placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-50"
                    >
                        {#each suppliers as supplier}
                            <option value={supplier.id}>{supplier.name}</option>
                        {/each}
                    </select>
                </div>
			</div>
			<div class="grid grid-cols-4 items-center gap-4">
				<Label for="price" class="text-right">价格</Label>
				<Input id="price" type="number" step="0.01" bind:value={formData.price} class="col-span-3" />
			</div>
            <div class="grid grid-cols-4 items-center gap-4">
				<Label for="tax_rate" class="text-right">税率(%)</Label>
				<Input id="tax_rate" type="number" step="0.01" bind:value={formData.tax_rate} class="col-span-3" />
			</div>
            {#if !editingProduct}
                <div class="grid grid-cols-4 items-center gap-4">
                    <Label for="stock" class="text-right">初始库存</Label>
                    <Input id="stock" type="number" bind:value={formData.stock_quantity} class="col-span-3" />
                </div>
            {/if}
            <div class="grid grid-cols-4 items-center gap-4">
				<Label for="description" class="text-right">描述</Label>
				<Input id="description" bind:value={formData.description} class="col-span-3" />
			</div>
		</div>
		<Dialog.DialogFooter>
			<Button type="submit" onclick={handleSave} disabled={isSaving}>
                {#if isSaving}
                    <Loader2 class="mr-2 h-4 w-4 animate-spin" />
                {/if}
                保存
            </Button>
		</Dialog.DialogFooter>
	</Dialog.DialogContent>
</Dialog.Dialog>

<AlertDialog.AlertDialog bind:open={isDeleteDialogOpen}>
	<AlertDialog.AlertDialogContent>
		<AlertDialog.AlertDialogHeader>
			<AlertDialog.AlertDialogTitle>确认删除?</AlertDialog.AlertDialogTitle>
			<AlertDialog.AlertDialogDescription>
				此操作无法撤销。这将永久删除商品 "{productToDelete?.name}"。
			</AlertDialog.AlertDialogDescription>
		</AlertDialog.AlertDialogHeader>
		<AlertDialog.AlertDialogFooter>
			<AlertDialog.AlertDialogCancel>取消</AlertDialog.AlertDialogCancel>
			<AlertDialog.AlertDialogAction onclick={handleDelete} class="bg-destructive text-destructive-foreground hover:bg-destructive/90" disabled={isDeleting}>
                {#if isDeleting}
                    <Loader2 class="mr-2 h-4 w-4 animate-spin" />
                {/if}
                删除
            </AlertDialog.AlertDialogAction>
		</AlertDialog.AlertDialogFooter>
	</AlertDialog.AlertDialogContent>
</AlertDialog.AlertDialog>
