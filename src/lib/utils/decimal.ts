import Decimal from "decimal.js";

// 与 Rust Decimal::round_dp 一致，单价按半偶舍入到分，再乘以包装数量。
export const Money = Decimal.clone({ precision: 40, rounding: Decimal.ROUND_HALF_EVEN });

export function lineAmount(price: string, quantity: number) {
	if (!Number.isSafeInteger(quantity) || quantity <= 0 || quantity > 2147483647)
		throw new RangeError("购买数量必须为有效的正整数");
	return new Money(price).toDecimalPlaces(2).times(quantity);
}
