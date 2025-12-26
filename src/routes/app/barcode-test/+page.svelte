<script lang="ts">
	import { Button } from "$lib/components/ui/button";
	import { Input } from "$lib/components/ui/input";
	import * as Card from "$lib/components/ui/card";
	import { Trash2, Plus, Scan, ShoppingCart } from "@lucide/svelte";
	import { toast } from "svelte-sonner";
	import {
		getProductUnitByBarcodeApi,
		getProductApi,
		type ProductUnit,
		type Product
	} from "$lib/api/client";
	import { calculateUnitPrice } from "$lib/utils/unit-converter";

	// 购物车项类型
	interface CartItem {
		id: string; // 唯一标识（用于删除）
		productUnit: ProductUnit;
		product: Product;
		quantity: number;
		unitPrice: number; // 单价（已计算价格系数）
		subtotal: number; // 小计
	}

	let barcode = $state("");
	let quantity = $state(1);
	let cartItems = $state<CartItem[]>([]);
	let isLoading = $state(false);
	let barcodeInput = $state<HTMLInputElement | null>(null);

	// 计算总价
	let totalPrice = $derived(
		cartItems.reduce((sum, item) => sum + item.subtotal, 0)
	);

	// 添加商品到购物车
	async function handleAddItem() {
		if (!barcode.trim()) {
			toast.error("请输入条形码");
			return;
		}

		if (quantity <= 0) {
			toast.error("数量必须大于0");
			return;
		}

		try {
			isLoading = true;

			// 1. 通过条形码查询产品单位
			const productUnit = await getProductUnitByBarcodeApi(barcode.trim());

			// 2. 查询产品信息获取价格
			const product = await getProductApi(productUnit.product_id);

			// 3. 计算单价（基本价格 × 转换系数 × 价格系数）
			const unitPrice = calculateUnitPrice(parseFloat(product.price), productUnit);

			// 4. 计算小计
			const subtotal = unitPrice * quantity;

			// 5. 添加到购物车
			const cartItem: CartItem = {
				id: `${Date.now()}-${Math.random()}`,
				productUnit,
				product,
				quantity,
				unitPrice,
				subtotal
			};

			cartItems = [...cartItems, cartItem];

			// 6. 清空输入，准备下一次扫描
			barcode = "";
			quantity = 1;
			barcodeInput?.focus();

			toast.success(`已添加: ${product.name} (${productUnit.unit_name})`);
		} catch (error) {
			console.error("添加商品失败:", error);
			if (error instanceof Error) {
				toast.error(`添加失败: ${error.message}`);
			} else {
				toast.error("添加失败: 未找到该条形码对应的商品");
			}
		} finally {
			isLoading = false;
		}
	}

	// 删除购物车项
	function handleRemoveItem(itemId: string) {
		cartItems = cartItems.filter((item) => item.id !== itemId);
		toast.success("已删除");
	}

	// 清空购物车
	function handleClearCart() {
		if (cartItems.length === 0) return;
		if (confirm("确定要清空购物车吗？")) {
			cartItems = [];
			toast.success("已清空");
		}
	}

	// 处理条形码输入框回车
	function handleBarcodeKeydown(e: KeyboardEvent) {
		if (e.key === "Enter") {
			handleAddItem();
		}
	}

	// 格式化价格显示
	function formatPrice(price: number): string {
		return price.toFixed(2);
	}
</script>

<div class="flex flex-col gap-4 p-4 md:p-8">
	<!-- 页面标题 -->
	<div class="flex items-center justify-between">
		<div>
			<h1 class="text-2xl font-bold tracking-tight flex items-center gap-2">
				<Scan class="h-6 w-6" />
				条形码测试
			</h1>
			<p class="text-muted-foreground">扫描或输入条形码，测试商品查询和价格计算</p>
		</div>
	</div>

	<!-- 条形码输入区 -->
	<Card.Root>
		<Card.Header>
			<Card.Title>扫描商品</Card.Title>
			<Card.Description>使用扫码枪扫描或手动输入条形码</Card.Description>
		</Card.Header>
		<Card.Content>
			<div class="flex gap-4">
				<div class="flex-1">
					<label for="barcode" class="text-sm font-medium mb-2 block">条形码</label>
					<Input
						id="barcode"
						bind:value={barcode}
						bind:ref={barcodeInput}
						placeholder="请扫描或输入条形码"
						onkeydown={handleBarcodeKeydown}
						disabled={isLoading}
						class="text-lg"
					/>
				</div>
				<div class="w-32">
					<label for="quantity" class="text-sm font-medium mb-2 block">数量</label>
					<Input
						id="quantity"
						type="number"
						bind:value={quantity}
						min="1"
						step="1"
						disabled={isLoading}
						class="text-lg"
					/>
				</div>
				<div class="flex items-end">
					<Button onclick={handleAddItem} disabled={isLoading} size="lg">
						<Plus class="mr-2 h-5 w-5" />
						添加
					</Button>
				</div>
			</div>
		</Card.Content>
	</Card.Root>

	<!-- 购物车列表 -->
	<Card.Root>
		<Card.Header>
			<div class="flex items-center justify-between">
				<div>
					<Card.Title class="flex items-center gap-2">
						<ShoppingCart class="h-5 w-5" />
						购物车
						{#if cartItems.length > 0}
							<span class="text-sm font-normal text-muted-foreground">
								({cartItems.length} 项商品)
							</span>
						{/if}
					</Card.Title>
					<Card.Description>已添加的商品列表</Card.Description>
				</div>
				{#if cartItems.length > 0}
					<Button variant="outline" onclick={handleClearCart} size="sm">
						<Trash2 class="mr-2 h-4 w-4" />
						清空
					</Button>
				{/if}
			</div>
		</Card.Header>
		<Card.Content>
			{#if cartItems.length === 0}
				<div class="text-center py-12 text-muted-foreground border-2 border-dashed rounded-lg">
					<ShoppingCart class="h-12 w-12 mx-auto mb-2 opacity-50" />
					<p>购物车是空的</p>
					<p class="text-xs mt-1">扫描条形码添加商品</p>
				</div>
			{:else}
				<div class="border rounded-lg overflow-hidden">
					<table class="w-full">
						<thead class="bg-muted/50">
							<tr class="text-left text-sm">
								<th class="px-4 py-3">商品名称</th>
								<th class="px-4 py-3">单位</th>
								<th class="px-4 py-3">条形码</th>
								<th class="px-4 py-3 text-right">单价</th>
								<th class="px-4 py-3 text-right">数量</th>
								<th class="px-4 py-3 text-right">小计</th>
								<th class="px-4 py-3 text-center">操作</th>
							</tr>
						</thead>
						<tbody class="divide-y">
							{#each cartItems as item (item.id)}
								<tr class="hover:bg-muted/30 transition-colors">
									<td class="px-4 py-3">
										<div>
											<div class="font-medium">{item.product.name}</div>
											<div class="text-xs text-muted-foreground">
												SKU: {item.product.sku}
											</div>
										</div>
									</td>
									<td class="px-4 py-3">
										<div class="flex flex-col">
											<span class="font-medium">{item.productUnit.unit_name}</span>
											{#if item.productUnit.level > 0}
												<span class="text-xs text-muted-foreground">
													= {item.productUnit.conversion_factor} {item.product.base_unit}
												</span>
											{/if}
										</div>
									</td>
									<td class="px-4 py-3">
										<code class="text-xs bg-muted px-2 py-1 rounded">
											{item.productUnit.barcode || "-"}
										</code>
									</td>
									<td class="px-4 py-3 text-right font-mono">
										¥{formatPrice(item.unitPrice)}
									</td>
									<td class="px-4 py-3 text-right font-medium">
										{item.quantity}
									</td>
									<td class="px-4 py-3 text-right font-mono text-lg font-semibold">
										¥{formatPrice(item.subtotal)}
									</td>
									<td class="px-4 py-3 text-center">
										<Button
											variant="ghost"
											size="sm"
											onclick={() => handleRemoveItem(item.id)}
											class="text-destructive hover:text-destructive"
										>
											<Trash2 class="h-4 w-4" />
										</Button>
									</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>

				<!-- 总价显示 -->
				<div class="mt-6 flex justify-end">
					<div class="bg-primary/10 px-6 py-4 rounded-lg border-2 border-primary">
						<div class="text-sm text-muted-foreground mb-1">总价</div>
						<div class="text-3xl font-bold text-primary">
							¥{formatPrice(totalPrice)}
						</div>
					</div>
				</div>

				<!-- 价格计算说明 -->
				<div class="mt-4 text-xs text-muted-foreground bg-muted/30 p-3 rounded-lg">
					<strong>价格计算公式：</strong>
					单价 = 产品基本价格 × 转换系数 × 价格系数 | 小计 = 单价 × 数量
				</div>
			{/if}
		</Card.Content>
	</Card.Root>
</div>
