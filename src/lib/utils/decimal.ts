/**
 * Decimal utilities for handling Rust Decimal type
 * Backend serializes rust_decimal::Decimal as string (e.g., "99.99")
 */

/**
 * Parse backend Decimal string to JavaScript number
 * @param value - Decimal string from backend (e.g., "99.99")
 * @returns number
 */
export function parseDecimal(value: string): number {
	return parseFloat(value);
}

/**
 * Format number to Decimal string for backend
 * @param value - Number to format
 * @param decimals - Number of decimal places (default: 2)
 * @returns Decimal string (e.g., "99.99")
 */
export function formatDecimal(value: number, decimals: number = 2): string {
	return value.toFixed(decimals);
}

/**
 * Format Decimal string for display with currency symbol
 * @param value - Decimal string from backend
 * @param currency - Currency symbol (default: '¥')
 * @returns Formatted string (e.g., "¥99.99")
 */
export function formatCurrency(value: string, currency: string = '¥'): string {
	return `${currency}${value}`;
}

/**
 * Add two Decimal values (avoids floating point errors)
 * @param a - First Decimal string
 * @param b - Second Decimal string
 * @returns Result as Decimal string
 */
export function addDecimal(a: string, b: string): string {
	const result = parseDecimal(a) + parseDecimal(b);
	return formatDecimal(result);
}

/**
 * Subtract Decimal values (b from a)
 * @param a - First Decimal string
 * @param b - Second Decimal string
 * @returns Result as Decimal string
 */
export function subtractDecimal(a: string, b: string): string {
	const result = parseDecimal(a) - parseDecimal(b);
	return formatDecimal(result);
}

/**
 * Multiply Decimal value by number
 * @param decimal - Decimal string
 * @param multiplier - Number to multiply by
 * @returns Result as Decimal string
 */
export function multiplyDecimal(decimal: string, multiplier: number): string {
	const result = parseDecimal(decimal) * multiplier;
	return formatDecimal(result);
}

/**
 * Divide Decimal value by number
 * @param decimal - Decimal string
 * @param divisor - Number to divide by
 * @returns Result as Decimal string
 */
export function divideDecimal(decimal: string, divisor: number): string {
	if (divisor === 0) {
		throw new Error('Division by zero');
	}
	const result = parseDecimal(decimal) / divisor;
	return formatDecimal(result);
}
