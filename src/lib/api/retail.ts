import { z } from "zod";
import { apiRequest } from "./client.ts";
import { DecimalSchema as amount, LoginResponseSchema } from "./schemas.ts";
import { invokeCommand } from "#lib/tauri/invoke.ts";

export const entry = z.object({
	id: z.int(),
	product_id: z.int(),
	name: z.string(),
	sku: z.string(),
	barcode: z.string().nullable(),
	unit: z.string(),
	category: z.string(),
	stock: z.int(),
	factor: amount,
	price: amount,
});
export const sale = z.object({
	id: z.int(),
	cashier: z.string(),
	customer_name: z.string(),
	payment: z.enum(["cash", "card"]),
	total: amount,
	received: amount,
	change_due: amount,
	created_at: z.string(),
	refunded_at: z.string().nullable(),
	refunded_by: z.string().nullable(),
	refund_reason: z.string().nullable(),
	print_status: z.enum(["submitted", "unconfirmed", "sending"]).nullable(),
	lines: z.array(
		z.object({
			name: z.string(),
			unit: z.string(),
			sku: z.string(),
			quantity: z.int(),
			price: amount,
		}),
	),
});
export const checkoutInput = z.object({
	request_id: z.uuid(),
	customer_id: z.int().nullable(),
	draft_id: z.int().nullable(),
	payment: z.enum(["cash", "card"]),
	received: amount,
	lines: z
		.array(
			z.object({ product_unit_id: z.int(), quantity: z.int().positive(), expected_price: amount }),
		)
		.min(1)
		.max(50),
});
const signed = z.string().regex(/^-?\d+(\.\d+)?$/);
const totals = z.object({
	sales: z.int(),
	refunds: z.int(),
	gross: amount,
	refunded: amount,
	cash: signed,
	card: signed,
});
export type Entry = z.infer<typeof entry>;
export type Checkout = z.infer<typeof checkoutInput>;
export type Sale = z.infer<typeof sale>;
export type Totals = z.infer<typeof totals>;

export async function catalog(q = "", unit_id?: number, signal?: AbortSignal) {
	const params = new URLSearchParams({ q });
	if (unit_id != null) params.set("unit_id", String(unit_id));
	return entry.array().parse(await apiRequest("/retail/catalog?" + params, { signal }));
}
export async function sales(q = "", before?: number) {
	const params = new URLSearchParams({ q });
	if (before) params.set("before", String(before));
	return sale.array().parse(await apiRequest("/sales?" + params));
}
export async function daily(date: Date) {
	const from = new Date(date);
	from.setHours(0, 0, 0, 0);
	const until = new Date(from);
	until.setDate(until.getDate() + 1);
	return totals.parse(
		await apiRequest(
			"/sales/summary?" +
				new URLSearchParams({ from: from.toISOString(), until: until.toISOString() }),
		),
	);
}
export async function checkout(input: Checkout) {
	return sale.parse(await apiRequest("/sales", { method: "POST", body: JSON.stringify(input) }));
}
export async function refund(id: number, reason: string) {
	return sale.parse(
		await apiRequest("/sales/" + id + "/refund", {
			method: "POST",
			body: JSON.stringify({ reason }),
		}),
	);
}
export const isDesktop = () => typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
export function native<T>(command: string, args: Record<string, unknown> = {}) {
	if (!isDesktop()) throw new Error("请在 Tauri 收银终端操作打印机");
	const { token } = LoginResponseSchema.parse(JSON.parse(localStorage.getItem("auth") ?? "null"));
	return invokeCommand<T>(command, { ...args, token });
}
export function printSale(id: number, automatic = false, copy = true) {
	return native<string | null>("print_sale", { id, automatic, copy });
}
export type Printer = {
	connection:
		| { kind: "off" }
		| { kind: "network"; ip: string; port: number }
		| { kind: "system"; queue: string };
	dots: number;
	auto: boolean;
	cut: boolean;
	store: string;
	graphics: "raster" | "epson";
};
export const message = (e: unknown) => (e instanceof Error ? e.message : "操作失败，请重试");
