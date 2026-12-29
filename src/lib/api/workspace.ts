import { z } from "zod";
import { apiRequest } from "./client.ts";
import { DecimalSchema } from "./schemas.ts";

const category = z.object({
	category: z.string(),
	products: z.int(),
	unavailable: z.int(),
	value: DecimalSchema,
});
const draft = z.object({
	customer_id: z.int().nullable(),
	id: z.int(),
	created_at: z.string(),
	customer_name: z.string(),
	total: DecimalSchema,
	lines: z.array(
		z.object({
			product_unit_id: z.int().nullable(),
			name: z.string(),
			unit: z.string(),
			quantity: z.int(),
			price: DecimalSchema,
		}),
	),
});
export type StockGroup = z.infer<typeof category>;
export type Draft = z.infer<typeof draft>;
export async function overview() {
	return category.array().parse(await apiRequest("/overview"));
}
export async function drafts() {
	return draft.array().parse(await apiRequest("/orders"));
}
export async function saveDraft(
	customer_id: number | null,
	lines: { product_unit_id: number; quantity: number; expected_price: string }[],
) {
	return z
		.int()
		.parse(
			await apiRequest("/orders", { method: "POST", body: JSON.stringify({ customer_id, lines }) }),
		);
}
export const removeDraft = (id: number) => apiRequest<void>("/orders/" + id, { method: "DELETE" });
