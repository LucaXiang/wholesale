import { toast } from "svelte-sonner";
import { utils, writeFile } from "xlsx";
import type { TableState } from "./table-state.svelte";

export interface CsvFieldConfig {
    key: string;      // API/Data key (e.g. "name")
    header: string;   // CSV Header (e.g. "供应商名称")
    required?: boolean;
    maxLength?: number;
    type?: 'string' | 'number' | 'boolean'; // Default is 'string'
    validate?: (value: any) => string | null; // Returns error message or null
    formatter?: (value: any, row?: any) => string | number | boolean; // Optional formatter for export
}

export interface TableOperationsConfig<T, CreateReq> {
    state: TableState<T>;
    csvFields: CsvFieldConfig[];
    apis: {
        list?: (params: any) => Promise<{ items: T[]; total: number }>;
        createBulk?: (data: CreateReq[]) => Promise<any>;
        deleteBulk?: (ids: any[]) => Promise<any>;
    };
    exportName?: string; // Filename base for export
    templateData?: any[]; // Data for CSV template
}

export class TableOperations<T = any, CreateReq = any> {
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
        this.config.csvFields.forEach(f => {
            map[f.header] = f.key;
        });
        return map;
    }

    exportCsv = () => {
        const { state, csvFields, exportName } = this.config;
        if (state.data.length === 0) {
            toast.warning("没有数据可导出");
            return;
        }

        const data = state.data.map(item => {
            const row: any = {};
            csvFields.forEach(f => {
                const rawValue = (item as any)[f.key];
                if (f.formatter) {
                    row[f.header] = f.formatter(rawValue, item);
                } else {
                    row[f.header] = rawValue;
                }
            });
            return row;
        });

        const ws = utils.json_to_sheet(data);
        const wb = utils.book_new();
        utils.book_append_sheet(wb, ws, "Sheet1");
        writeFile(wb, `${exportName || 'Export'}_${new Date().toISOString().slice(0, 10)}.csv`);
    }

    async handleImport(rawData: any[]) {
        const { state, csvFields, apis } = this.config;
        
        if (!apis.createBulk) {
            console.warn("createBulk API not configured");
            return;
        }

        this.isImporting = true;
        try {
            const headerMap = this.headerMap;
            const fieldConfigMap = new Map(csvFields.map(f => [f.key, f]));

            const items: CreateReq[] = rawData.map((row, index) => {
                const item: any = {};
                
                // Map fields
                for (const [csvHeader, value] of Object.entries(row)) {
                    const key = headerMap[csvHeader];
                    if (key) {
                        const fieldConfig = fieldConfigMap.get(key);
                        const strValue = String(value || "").trim();

                        if (fieldConfig?.type === 'number') {
                            if (strValue !== "") {
                                const num = Number(strValue);
                                item[key] = isNaN(num) ? strValue : num;
                            } else {
                                item[key] = null;
                            }
                        } else if (fieldConfig?.type === 'boolean') {
                             if (strValue.toLowerCase() === 'true' || strValue === '1' || strValue === 'yes' || strValue === '是') {
                                item[key] = true;
                             } else if (strValue.toLowerCase() === 'false' || strValue === '0' || strValue === 'no' || strValue === '否') {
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
                    const value = item[field.key];
                    
                    // Required check
                    if (field.required) {
                        if (value === null || value === undefined || value === "") {
                            throw new Error(`第 ${index + 1} 行: 缺少 '${field.header}'`);
                        }
                    }

                    // Type check
                    if (field.type === 'number' && value !== null && value !== undefined) {
                        if (typeof value !== 'number') {
                            throw new Error(`第 ${index + 1} 行: ${field.header} 必须是有效数字`);
                        }
                    }

                    // Max length check
                    if (field.maxLength && value && String(value).length > field.maxLength) {
                        throw new Error(`第 ${index + 1} 行: ${field.header} 过长 (最大 ${field.maxLength} 字符)`);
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

    handleExport() {
        const { state, csvFields, exportName } = this.config;
        
        if (state.selected.length === 0) {
             toast.warning("请先选择要导出的数据");
             return;
        }

        // Filter selected data
        const dataToExport = state.data
            .filter((item: any) => state.selected.some((id) => String(id) === String(item.id)))
            .map((item: any) => {
                const row: any = {};
                csvFields.forEach(field => {
                    // Use the header as key for CSV
                    const value = item[field.key];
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
            // Fetch all data (pageSize: 0 means no limit/all for server-side pagination)
            // Use current search filters if any
            const res = await apis.list({
                page: 1,
                pageSize: 0,
                search: state.searchQuery,
                searchKey: state.searchKey
            });

            if (res.items.length === 0) {
                toast.dismiss(toastId);
                toast.warning("没有数据可导出");
                return;
            }

            const dataToExport = res.items.map((item: any) => {
                const row: any = {};
                csvFields.forEach(field => {
                    const value = item[field.key];
                    if (field.formatter) {
                        row[field.header] = field.formatter(value, item);
                    } else {
                        row[field.header] = value === null || value === undefined ? "" : value;
                    }
                });
                return row;
            });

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
            toast.error("批量删除失败: " + (error as any).message);
        } finally {
            this.isBulkDeleting = false;
        }
    }
}
