<script lang="ts">
    import * as DropdownMenu from "$lib/components/ui/dropdown-menu";
    import * as Tooltip from "$lib/components/ui/tooltip";
    import { Button, buttonVariants } from "$lib/components/ui/button";
    import { Ellipsis, FileDown, Upload } from "@lucide/svelte";
    import { utils, writeFile, read } from "xlsx";
    import { toast } from "svelte-sonner";
    import { type Snippet } from "svelte";

    let { 
        templateData, 
        fileName = "template", 
        onImport,
        onExportAll,
        trigger
    } = $props<{
        templateData: any[];
        fileName?: string;
        onImport: (data: any[]) => void;
        onExportAll?: () => void;
        trigger?: Snippet;
    }>();

    let fileInput: HTMLInputElement;

    function handleDownloadTemplate() {
        const ws = utils.json_to_sheet(templateData);
        const wb = utils.book_new();
        utils.book_append_sheet(wb, ws, "Template");
        writeFile(wb, `${fileName}.csv`, { bookType: "csv" });
    }

    function handleImportClick() {
        fileInput.click();
    }

    async function handleFileChange(e: Event) {
        const target = e.target as HTMLInputElement;
        const file = target.files?.[0];
        
        if (!file) return;

        try {
            const data = await file.arrayBuffer();
            const workbook = read(data);
            const firstSheetName = workbook.SheetNames[0];
            const worksheet = workbook.Sheets[firstSheetName];
            const jsonData = utils.sheet_to_json(worksheet);
            
            onImport(jsonData);
            
            // Reset input
            target.value = '';
        } catch (error) {
            console.error("Error parsing CSV/Excel:", error);
            toast.error("文件解析失败");
        }
    }
</script>

<input 
    type="file" 
    accept=".csv, .xlsx, .xls" 
    class="hidden" 
    bind:this={fileInput}
    onchange={handleFileChange}
/>

<DropdownMenu.Root>
    {#if trigger}
        <DropdownMenu.Trigger>
            {@render trigger()}
        </DropdownMenu.Trigger>
    {:else}
        <Tooltip.Root>
            <Tooltip.Trigger>
                {#snippet child({ props })}
                    <DropdownMenu.Trigger
                        {...props}
                        class={buttonVariants({ variant: "outline", size: "icon" })}
                    >
                        <Ellipsis class="h-4 w-4" />
                    </DropdownMenu.Trigger>
                {/snippet}
            </Tooltip.Trigger>
            <Tooltip.Content>
                <p>导入/导出</p>
            </Tooltip.Content>
        </Tooltip.Root>
    {/if}
    <DropdownMenu.Content align="end">
        <DropdownMenu.Item onclick={handleDownloadTemplate} class="cursor-pointer">
            <FileDown class="mr-2 h-4 w-4" />
            下载模板
        </DropdownMenu.Item>
        <DropdownMenu.Item onclick={handleImportClick} class="cursor-pointer">
            <Upload class="mr-2 h-4 w-4" />
            导入数据
        </DropdownMenu.Item>
        {#if onExportAll}
            <DropdownMenu.Separator />
            <DropdownMenu.Item onclick={onExportAll} class="cursor-pointer">
                <FileDown class="mr-2 h-4 w-4" />
                导出所有
            </DropdownMenu.Item>
        {/if}
    </DropdownMenu.Content>
</DropdownMenu.Root>
