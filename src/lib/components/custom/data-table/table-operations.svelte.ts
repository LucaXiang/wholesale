import { SvelteDate, SvelteMap } from "svelte/reactivity";
import { toast } from "svelte-sonner";
import type { ListParams } from "#lib/api/client.ts";
import type { TableState } from "./table-state.svelte";

export interface CsvFieldConfig {
	key: string; // API/Data key (e.g. "name")
	header: string; // CSV Header (e.g. "供应商名称")
	required?: boolean;
	maxLength?: number;
	type?: "string" | "number" | "boolean"; // Default is 'string'
	validate?: (value: unknown) => string | null; // Returns error message or null
	formatter?: (value: unknown, row?: unknown) => string | number | boolean; // Optional formatter for export
}

export interface TableOperationsConfig<T extends { id: number }, CreateReq> {
	state: TableState<T>;
	csvFields: CsvFieldConfig[];
	apis: {
		list?: (
			params: Required<Pick<ListParams, "page" | "pageSize">> & ListParams,
		) => Promise<{ items: T[]; total: number }>;
		createBulk?: (data: CreateReq[]) => Promise<unknown>;
		deleteBulk?: (ids: number[]) => Promise<unknown>;
	};
	exportName?: string; // Filename base for export
	templateData?: Record<string, unknown>[]; // Data for CSV template
}

export class TableOperations<T extends { id: number }, CreateReq> {
	config: TableOperationsConfig<T, CreateReq>;

	// UI States
	isImporting = $state(false);
	isBulkDeleting = $state(false);
	isBulkDeleteConfirmOpen = $state(false);

	constructor(config: TableOperationsConfig<T, CreateReq>) {
		this.config = config;
	}

	// Helper to get mapping from CSV Header -> Data Key
	private get headerMap(): Record<string, string> {
		const map: Record<string, string> = {};
		this.config.csvFields.forEach((f) => {
			map[f.header] = f.key;
		});
		return map;
	}

	exportCsv = async () => {
		const { state, csvFields, exportName } = this.config;
		if (state.data.length === 0) {
			toast.warning("没有数据可导出");
			return;
		}

		const data = state.data.map((item) => {
			const row: Record<string, unknown> = {};
			csvFields.forEach((f) => {
				const rawValue = item[f.key as keyof T];
				if (f.formatter) {
					row[f.header] = f.formatter(rawValue, item);
				} else {
					row[f.header] = rawValue;
				}
			});
			return row;
		});

		const { utils, writeFile } = await import("xlsx");
		const ws = utils.json_to_sheet(data);
		const wb = utils.book_new();
		utils.book_append_sheet(wb, ws, "Sheet1");
		writeFile(wb, `${exportName || "Export"}_${new SvelteDate().toISOString().slice(0, 10)}.csv`);
	};

	async handleImport(rawData: Record<string, unknown>[]) {
		const { state, csvFields, apis } = this.config;

		if (!apis.createBulk) {
			console.warn("createBulk API not configured");
			return;
		}

		this.isImporting = true;
		try {
			const headerMap = this.headerMap;
			const fieldConfigMap = new SvelteMap(csvFields.map((f) => [f.key, f]));

			const items: CreateReq[] = rawData.map((row, index) => {
				const item: Record<string, unknown> = {};

				// Map fields
				for (const [csvHeader, value] of Object.entries(row)) {
					const key = headerMap[csvHeader];
					if (key) {
						const fieldConfig = fieldConfigMap.get(key);
						const strValue = String(value ?? "").trim();

						if (fieldConfig?.type === "number") {
							if (strValue !== "") {
								const num = Number(strValue);
								item[key] = !Number.isFinite(num) ? strValue : num;
							} else {
								item[key] = null;
							}
						} else if (fieldConfig?.type === "boolean") {
							if (
								strValue.toLowerCase() === "true" ||
								strValue === "1" ||
								strValue === "yes" ||
								strValue === "是"
							) {
								item[key] = true;
							} else if (
								strValue.toLowerCase() === "false" ||
								strValue === "0" ||
								strValue === "no" ||
								strValue === "否"
							) {
								item[key] = false;
							} else {
								item[key] = null;
							}
						} else {
							item[key] = strValue;
						}
					}
				}

				// Validation
				for (const field of csvFields) {
					const value = item[String(field.key)];

					// Required check
					if (field.required) {
						if (value === null || value === undefined || value === "") {
							throw new Error(`第 ${index + 1} 行: 缺少 '${field.header}'`);
						}
					}

					// Type check
					if (field.type === "number" && value !== null && value !== undefined) {
						if (typeof value !== "number") {
							throw new Error(`第 ${index + 1} 行: ${field.header} 必须是有效数字`);
						}
					}

					// Max length check
					if (field.maxLength && value && String(value).length > field.maxLength) {
						throw new Error(
							`第 ${index + 1} 行: ${field.header} 过长 (最大 ${field.maxLength} 字符)`,
						);
					}

					// Custom validation
					if (field.validate) {
						const error = field.validate(value);
						if (error) {
							throw new Error(`第 ${index + 1} 行: ${error}`);
						}
					}
				}

				return item as CreateReq;
			});

			if (items.length === 0) {
				toast.warning("没有可导入的数据");
				return;
			}

			await apis.createBulk(items);
			toast.success(`成功导入 ${items.length} 条数据`);
			state.load();
		} catch (error) {
			console.error("Import error:", error);
			if (error instanceof Error) {
				toast.error(error.message);
			} else {
				toast.error("导入失败");
			}
		} finally {
			this.isImporting = false;
		}
	}

	async handleExport() {
		const { state, csvFields, exportName } = this.config;

		if (state.selected.length === 0) {
			toast.warning("请先选择要导出的数据");
			return;
		}

		// Filter selected data
		const dataToExport = state.data
			.filter((item: T) => state.selected.includes(item.id))
			.map((item: T) => {
				const row: Record<string, unknown> = {};
				csvFields.forEach((field) => {
					// Use the header as key for CSV
					const value = item[field.key as keyof T];
					if (field.formatter) {
						row[field.header] = field.formatter(value, item);
					} else {
						row[field.header] = value === null || value === undefined ? "" : value;
					}
				});
				return row;
			});

		if (dataToExport.length === 0) {
			toast.error("没有可导出的数据");
			return;
		}

		const { utils, writeFile } = await import("xlsx");
		const ws = utils.json_to_sheet(dataToExport);
		const wb = utils.book_new();
		utils.book_append_sheet(wb, ws, "Sheet1");
		writeFile(wb, `${exportName || "export"}.csv`, { bookType: "csv" });
		toast.success(`成功导出 ${dataToExport.length} 条数据`);
	}

	async handleExportAll() {
		const { state, csvFields, exportName, apis } = this.config;

		if (!apis.list) {
			toast.warning("未配置列表接口，无法导出全部");
			return;
		}

		const toastId = toast.loading("正在导出全部数据...");

		try {
			const filters = {
				pageSize: 500,
				search: state.searchQuery,
				searchKey: state.searchKey,
				sortBy: state.sortBy,
				sortOrder: state.sortOrder,
			};
			const res = await apis.list({ ...filters, page: 1 });
			for (let page = 2; res.items.length < res.total; page++) {
				const next = await apis.list({ ...filters, page });
				if (!next.items.length) throw new Error("数据已发生变化，请重新导出");
				res.items.push(...next.items);
			}

			if (res.items.length === 0) {
				toast.dismiss(toastId);
				toast.warning("没有数据可导出");
				return;
			}

			const dataToExport = res.items.map((item: T) => {
				const row: Record<string, unknown> = {};
				csvFields.forEach((field) => {
					const value = item[field.key as keyof T];
					if (field.formatter) {
						row[field.header] = field.formatter(value, item);
					} else {
						row[field.header] = value === null || value === undefined ? "" : value;
					}
				});
				return row;
			});

			const { utils, writeFile } = await import("xlsx");
			const ws = utils.json_to_sheet(dataToExport);
			const wb = utils.book_new();
			utils.book_append_sheet(wb, ws, "Sheet1");
			writeFile(wb, `${exportName || "export"}_all.csv`, { bookType: "csv" });

			toast.dismiss(toastId);
			toast.success(`成功导出 ${res.items.length} 条数据`);
		} catch (error) {
			console.error("Export all error:", error);
			toast.dismiss(toastId);
			toast.error("导出失败");
		}
	}

	get templateData() {
		return this.config.templateData || [];
	}

	async handleBulkDelete() {
		const { state, apis } = this.config;

		if (!apis.deleteBulk) {
			console.warn("deleteBulk API not configured");
			return;
		}

		// If called directly, just open the dialog if not already processing
		if (!this.isBulkDeleting && !this.isBulkDeleteConfirmOpen) {
			this.isBulkDeleteConfirmOpen = true;
			return;
		}

		if (state.selected.length === 0) return;

		this.isBulkDeleting = true;
		try {
			// Pass the selected IDs directly. The API function wrapper should handle type conversion if needed.
			await apis.deleteBulk(state.selected);
			toast.success(`成功删除 ${state.selected.length} 条数据`);
			state.clearSelection();
			state.load();
			this.isBulkDeleteConfirmOpen = false;
		} catch (error) {
			console.error(error);
			toast.error("批量删除失败: " + (error instanceof Error ? error.message : String(error)));
		} finally {
			this.isBulkDeleting = false;
		}
	}
}
