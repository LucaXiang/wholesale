import { toast } from "svelte-sonner";

// Event detail types
interface ConfirmDialogDetail {
    title: string;
    description: string;
    resolve: (value: boolean) => void;
}

interface AlertDialogDetail {
    title: string;
    description: string;
}

// Custom event implementation
export const messageBox = {
    alert: (msg: string, desc: string = "") => {
        const event = new CustomEvent<AlertDialogDetail>('messagebox:alert', {
            detail: { title: msg, description: desc }
        });
        window.dispatchEvent(event);
    },
    confirm: (msg: string, desc: string = "") => {
        return new Promise<boolean>((resolve) => {
            const event = new CustomEvent<ConfirmDialogDetail>('messagebox:confirm', {
                detail: { title: msg, description: desc, resolve }
            });
            window.dispatchEvent(event);
        });
    },
    toast: {
        success: (msg: string) => toast.success(msg),
        error: (msg: string) => toast.error(msg),
        info: (msg: string) => toast.info(msg),
        warning: (msg: string) => toast.warning(msg),
    }
};
