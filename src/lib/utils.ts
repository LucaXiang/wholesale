import { clsx, type ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";

export function cn(...inputs: ClassValue[]) {
	return twMerge(clsx(inputs));
}

// eslint-disable-next-line @typescript-eslint/no-explicit-any
export type WithoutChild<T> = T extends { child?: any } ? Omit<T, "child"> : T;
// eslint-disable-next-line @typescript-eslint/no-explicit-any
export type WithoutChildren<T> = T extends { children?: any } ? Omit<T, "children"> : T;
export type WithoutChildrenOrChild<T> = WithoutChildren<WithoutChild<T>>;
export type WithElementRef<T, U extends HTMLElement = HTMLElement> = T & { ref?: U | null };

const euro = new Intl.NumberFormat("de-DE", {
	style: "currency",
	currency: "EUR",
});

export function formatCurrency(amount: number | string | null | undefined): string {
	if (amount == null || amount === "" || !Number.isFinite(Number(amount))) return "—";
	return euro.format(amount as number | Intl.StringNumericLiteral);
}
