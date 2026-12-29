/**
 * 产品单位转换工具
 * 用于在不同包装单位之间进行数量和价格转换
 */

import { formatCurrency } from "#lib/utils.ts";
import type { ProductUnit } from "#lib/api/client.ts";

/**
 * 将指定单位的数量转换为基本单位数量
 * @param quantity 数量
 * @param unit 单位信息
 * @returns 基本单位数量
 */
export function toBaseUnit(quantity: number, unit: ProductUnit): number {
	return quantity * parseFloat(unit.conversion_factor.toString());
}

/**
 * 将基本单位数量转换为指定单位数量
 * @param baseQuantity 基本单位数量
 * @param unit 目标单位信息
 * @returns 目标单位数量
 */
export function fromBaseUnit(baseQuantity: number, unit: ProductUnit): number {
	return baseQuantity / parseFloat(unit.conversion_factor.toString());
}

/**
 * 在两个单位之间转换数量
 * @param quantity 源数量
 * @param fromUnit 源单位
 * @param toUnit 目标单位
 * @returns 目标单位数量
 */
export function convertQuantity(
	quantity: number,
	fromUnit: ProductUnit,
	toUnit: ProductUnit,
): number {
	// 先转为基本单位，再转为目标单位
	const baseQuantity = toBaseUnit(quantity, fromUnit);
	return fromBaseUnit(baseQuantity, toUnit);
}

/**
 * 计算指定单位的价格
 * @param baseUnitPrice 基本单位价格
 * @param unit 单位信息
 * @returns 该单位的价格
 */
export function calculateUnitPrice(baseUnitPrice: number, unit: ProductUnit): number {
	const conversionFactor = parseFloat(unit.conversion_factor.toString());
	const priceMultiplier = parseFloat(unit.price_multiplier.toString());
	return baseUnitPrice * conversionFactor * priceMultiplier;
}

/**
 * 计算指定数量和单位的总价
 * @param quantity 数量
 * @param baseUnitPrice 基本单位价格
 * @param unit 单位信息
 * @returns 总价
 */
export function calculateTotalPrice(
	quantity: number,
	baseUnitPrice: number,
	unit: ProductUnit,
): number {
	const unitPrice = calculateUnitPrice(baseUnitPrice, unit);
	return quantity * unitPrice;
}

/**
 * 格式化单位显示
 * @param quantity 数量
 * @param unit 单位信息
 * @param showConversion 是否显示转换说明
 * @returns 格式化后的字符串，如 "10盒 (1000个)"
 */
export function formatUnitDisplay(
	quantity: number,
	unit: ProductUnit,
	showConversion: boolean = false,
): string {
	if (!showConversion || unit.level === 0) {
		return `${quantity}${unit.unit_name}`;
	}

	const baseQuantity = toBaseUnit(quantity, unit);
	return `${quantity}${unit.unit_name} (${baseQuantity}${unit.description ? " " + unit.description : ""})`;
}

/**
 * 格式化价格显示
 * @param baseUnitPrice 基本单位价格
 * @param unit 单位信息
 * @param baseUnitName 基本单位名称（可选）
 * @returns 格式化后的价格字符串，如 "100,00 €/盒"
 */
export function formatPriceDisplay(
	baseUnitPrice: number,
	unit: ProductUnit,
	baseUnitName?: string,
): string {
	const unitPrice = calculateUnitPrice(baseUnitPrice, unit);
	let priceStr = `${formatCurrency(unitPrice)}/${unit.unit_name}`;

	// 如果不是基本单位且提供了基本单位名称，显示换算
	if (unit.level > 0 && baseUnitName) {
		const perBaseUnit = unitPrice / parseFloat(unit.conversion_factor.toString());
		priceStr += ` (${formatCurrency(perBaseUnit)}/${baseUnitName})`;
	}

	return priceStr;
}

/**
 * 获取默认单位
 * @param units 单位列表
 * @returns 默认单位，如果没有标记默认则返回基本单位（level=0）
 */
export function getDefaultUnit(units: ProductUnit[]): ProductUnit | null {
	if (units.length === 0) return null;

	// 先找标记为默认的单位
	const defaultUnit = units.find((u) => u.is_default);
	if (defaultUnit) return defaultUnit;

	// 找基本单位（level = 0）
	const baseUnit = units.find((u) => u.level === 0);
	if (baseUnit) return baseUnit;

	// 返回第一个单位
	return units[0];
}

/**
 * 按层级排序单位
 * @param units 单位列表
 * @returns 排序后的单位列表
 */
export function sortUnitsByLevel(units: ProductUnit[]): ProductUnit[] {
	return [...units].sort((a, b) => a.level - b.level);
}

/**
 * 获取可采购的单位
 * @param units 单位列表
 * @returns 可采购的单位列表
 */
export function getPurchasableUnits(units: ProductUnit[]): ProductUnit[] {
	return units.filter((u) => u.is_purchasable && u.is_active);
}

/**
 * 获取可销售的单位
 * @param units 单位列表
 * @returns 可销售的单位列表
 */
export function getSalableUnits(units: ProductUnit[]): ProductUnit[] {
	return units.filter((u) => u.is_salable && u.is_active);
}

/**
 * 通过条码查找单位
 * @param units 单位列表
 * @param barcode 条码
 * @returns 找到的单位或null
 */
export function findUnitByBarcode(units: ProductUnit[], barcode: string): ProductUnit | null {
	return units.find((u) => u.barcode === barcode && u.is_active) || null;
}

/**
 * 验证数量转换是否会有精度损失
 * @param quantity 源数量
 * @param fromUnit 源单位
 * @param toUnit 目标单位
 * @param tolerance 允许的误差范围（默认0.0001）
 * @returns 是否有精度损失
 */
export function hasConversionPrecisionLoss(
	quantity: number,
	fromUnit: ProductUnit,
	toUnit: ProductUnit,
	tolerance: number = 0.0001,
): boolean {
	const converted = convertQuantity(quantity, fromUnit, toUnit);
	const backConverted = convertQuantity(converted, toUnit, fromUnit);
	return Math.abs(backConverted - quantity) > tolerance;
}
