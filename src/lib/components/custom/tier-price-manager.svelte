<script lang="ts">
    import { Button } from "$lib/components/ui/button";
    import * as Table from "$lib/components/ui/table";
    import { LoaderCircle, Plus, Pencil, Trash2 } from "@lucide/svelte";
    import { toast } from "svelte-sonner";
    import TierPriceFormDialog from './tier-price-form-dialog.svelte';
    import {
        getProductUnitsApi,
        getTierPricesApi,
        createTierPriceApi,
        updateTierPriceApi,
        deleteTierPriceApi,
        type TierPrice,
        type ProductUnit
    } from '$lib/api/client';

    interface Props {
        productId?: number;
    }

    let { productId }: Props = $props();

    let isLoading = $state(false);
    let units = $state<ProductUnit[]>([]);
    let tierPrices = $state<TierPrice[]>([]);
    
    // Dialog state
    let dialogOpen = $state(false);
    let editingTier = $state<TierPrice | null>(null);
    let isSubmitting = $state(false);

    $effect(() => {
        if (productId) {
            loadData(productId);
        } else {
            // Reset if no product ID (e.g. create mode)
            units = [];
            tierPrices = [];
        }
    });

    async function loadData(pid: number) {
        isLoading = true;
        try {
            // 1. Load units
            units = await getProductUnitsApi(pid);
            
            // 2. Load all tier prices
            // Fetch for each unit
            if (units.length > 0) {
                const pricesPromises = units.map(u => getTierPricesApi(u.id));
                const results = await Promise.all(pricesPromises);
                tierPrices = results.flat();
            } else {
                tierPrices = [];
            }
            
        } catch (e) {
            console.error("Failed to load tier prices", e);
            toast.error("加载阶梯价格失败");
        } finally {
            isLoading = false;
        }
    }

    function handleAdd() {
        editingTier = null;
        dialogOpen = true;
    }

    function handleEdit(tier: TierPrice) {
        editingTier = tier;
        dialogOpen = true;
    }

    async function handleDelete(tier: TierPrice) {
        if (!confirm('确定要删除此阶梯价格吗？')) return;
        
        try {
            await deleteTierPriceApi(tier.id);
            toast.success("删除成功");
            if (productId) loadData(productId);
        } catch (e) {
            console.error("Failed to delete tier price", e);
            toast.error("删除失败");
        }
    }

    async function handleSubmit(data: any) {
        isSubmitting = true;
        try {
            if (editingTier) {
                await updateTierPriceApi(editingTier.id, data);
                toast.success("更新成功");
            } else {
                await createTierPriceApi(data);
                toast.success("创建成功");
            }
            dialogOpen = false;
            if (productId) loadData(productId);
        } catch (e) {
            console.error("Failed to save tier price", e);
            toast.error("保存失败");
        } finally {
            isSubmitting = false;
        }
    }
    
    // Helper to get unit name
    function getUnitName(unitId: number) {
        const unit = units.find(u => u.id === unitId);
        return unit ? unit.unit_name : `ID: ${unitId}`;
    }
</script>

<div class="space-y-4">
    <div class="flex justify-between items-center">
        <div class="space-y-1">
            <h3 class="text-lg font-medium">阶梯价格列表</h3>
            <p class="text-sm text-muted-foreground">
                管理不同购买数量下的价格优惠
            </p>
        </div>
        <Button size="sm" onclick={handleAdd} disabled={!productId || isLoading || units.length === 0}>
            <Plus class="mr-2 h-4 w-4" />
            新增阶梯价格
        </Button>
    </div>

    {#if !productId}
        <div class="p-8 text-center text-muted-foreground border rounded-lg bg-muted/10">
            <p>请先保存商品，然后再配置阶梯价格。</p>
        </div>
    {:else if isLoading}
        <div class="flex justify-center p-8">
            <LoaderCircle class="h-6 w-6 animate-spin" />
        </div>
    {:else if tierPrices.length === 0}
        <div class="p-8 text-center text-muted-foreground border rounded-lg bg-muted/10">
            暂无阶梯价格数据
        </div>
    {:else}
        <div class="border rounded-md">
            <Table.Root>
                <Table.Header>
                    <Table.Row>
                        <Table.Head>产品单位</Table.Head>
                        <Table.Head>最小数量</Table.Head>
                        <Table.Head>单价</Table.Head>
                        <Table.Head class="w-25">操作</Table.Head>
                    </Table.Row>
                </Table.Header>
                <Table.Body>
                    {#each tierPrices as tier}
                        <Table.Row>
                            <Table.Cell>{getUnitName(tier.product_unit_id)}</Table.Cell>
                            <Table.Cell>{tier.min_quantity}</Table.Cell>
                            <Table.Cell>¥{tier.price}</Table.Cell>
                            <Table.Cell>
                                <div class="flex items-center gap-2">
                                    <Button variant="ghost" size="icon" class="h-8 w-8" onclick={() => handleEdit(tier)}>
                                        <Pencil class="h-4 w-4" />
                                    </Button>
                                    <Button variant="ghost" size="icon" class="h-8 w-8 text-destructive" onclick={() => handleDelete(tier)}>
                                        <Trash2 class="h-4 w-4" />
                                    </Button>
                                </div>
                            </Table.Cell>
                        </Table.Row>
                    {/each}
                </Table.Body>
            </Table.Root>
        </div>
    {/if}

    <TierPriceFormDialog
        bind:open={dialogOpen}
        initialData={editingTier}
        isLoading={isSubmitting}
        onSubmit={handleSubmit}
        availableUnits={units}
    />
</div>
