import type { ZodSchema } from "zod";

export type FieldType = "text" | "number" | "email" | "tel" | "textarea" | "select" | "date" | "picker" | "switch" | "password" | "permissions" | "customer_group" | "color";

export interface FieldOption {
    label: string;
    value: string | number;
    [key: string]: any; // Allow extra fields
}

export interface FieldConfig {
    name: string;       // Key in the data object
    label: string;      // Display label
    type?: FieldType;   // Default: "text"
    placeholder?: string;
    required?: boolean; // For UI indication (red asterisk)
    disabled?: boolean;
    readonly?: boolean;
    options?: FieldOption[]; // For select inputs
    loadOptions?: (query: string) => Promise<FieldOption[]>; // For picker inputs
    labelKey?: string; // Key in the data object to get the display label for picker
    storageKey?: string; // Key for local storage caching
    renderOption?: (option: FieldOption) => any; // Custom render function for picker options (returns Snippet in Svelte 5 but typed as any here to avoid importing Snippet type in strict TS)
    // Or simpler: list of keys to display
    displayFields?: { key: string; label?: string }[]; 
    description?: string;
    className?: string; // Custom class for the container
    action?: {
        label: string;
        onClick: () => Promise<string | number>;
    };
}

export interface FormTab {
    id: string;
    label: string;
    fields?: FieldConfig[];
    content?: any; // Snippet
}

export interface FormConfig<T = any> {
    title: string;          // e.g., "供应商"
    description?: string;   // e.g., "请填写详细信息"
    tabs: FormTab[];
    defaultData: T;
    schema: ZodSchema;
}
