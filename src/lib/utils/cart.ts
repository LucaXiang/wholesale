import { Money } from "./decimal.ts";
import type { Entry } from "../api/retail.ts";

export type CartLine = { item: Entry; quantity: number };

// Different packs of the same product share the same stock in base units.
export function checkCart(lines: CartLine[]): string {
	const balances = new Map<number, InstanceType<typeof Money>>();
	for (const { item, quantity } of lines) {
		if (!Number.isInteger(quantity) || quantity < 1 || quantity > 2147483647)
			return "数量必须为正整数";
		const used = new Money(item.factor).times(quantity);
		if (!used.isInteger()) return item.name + " 换算后的基础数量必须是整数";
		const balance = (balances.get(item.product_id) ?? new Money(item.stock)).minus(used);
		if (balance.isNegative()) return item.name + " 库存不足，请调整数量";
		balances.set(item.product_id, balance);
	}
	return "";
}
export function tender(text: string) {
	const value = text.trim().replace(",", ".");
	return /^\d{1,20}(\.\d{1,2})?$/.test(value) ? new Money(value) : null;
}
