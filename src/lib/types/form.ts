import type { ZodSchema } from "zod";

export type FieldType = "text" | "number" | "email" | "tel" | "textarea" | "select" | "date";

export interface FieldOption {
    label: string;
    value: string | number;
}

export interface FieldConfig {
    name: string;       // Key in the data object
    label: string;      // Display label
    type?: FieldType;   // Default: "text"
    placeholder?: string;
    required?: boolean; // For UI indication (red asterisk)
    disabled?: boolean;
    options?: FieldOption[]; // For select inputs
    description?: string;
    className?: string; // Custom class for the container
}

export interface FormTab {
    id: string;
    label: string;
    fields: FieldConfig[];
}

export interface FormConfig<T = any> {
    title: string;          // e.g., "供应商"
    description?: string;   // e.g., "请填写详细信息"
    tabs: FormTab[];
    defaultData: T;
    schema: ZodSchema;
}
