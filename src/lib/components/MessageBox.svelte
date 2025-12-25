<script lang="ts">
  import * as AlertDialog from "$lib/components/ui/alert-dialog";
  import { onMount } from "svelte";

  let open = $state(false);
  let title = $state("");
  let description = $state("");
  let onConfirm = $state<() => void>(() => {});
  let onCancel = $state<() => void>(() => {});
  let confirmText = $state("确认");
  let cancelText = $state("取消");
  let isAlert = $state(false);

  onMount(() => {
    const handleAlert = (e: CustomEvent<{title: string, description: string}>) => {
      title = e.detail.title;
      description = e.detail.description;
      confirmText = "确定";
      isAlert = true;
      onConfirm = () => {
        open = false;
      };
      open = true;
    };

    const handleConfirm = (e: CustomEvent<{title: string, description: string, resolve: (v: boolean) => void}>) => {
      title = e.detail.title;
      description = e.detail.description;
      confirmText = "确认";
      cancelText = "取消";
      isAlert = false;
      
      onConfirm = () => {
        e.detail.resolve(true);
        open = false;
      };
      
      onCancel = () => {
        e.detail.resolve(false);
        open = false;
      };
      
      open = true;
    };

    window.addEventListener('messagebox:alert', handleAlert as EventListener);
    window.addEventListener('messagebox:confirm', handleConfirm as EventListener);

    return () => {
      window.removeEventListener('messagebox:alert', handleAlert as EventListener);
      window.removeEventListener('messagebox:confirm', handleConfirm as EventListener);
    };
  });
</script>

<AlertDialog.Root bind:open>
  <AlertDialog.Content>
    <AlertDialog.Header>
      <AlertDialog.Title>{title}</AlertDialog.Title>
      {#if description}
        <AlertDialog.Description>{description}</AlertDialog.Description>
      {/if}
    </AlertDialog.Header>
    <AlertDialog.Footer>
      {#if !isAlert}
        <AlertDialog.Cancel onclick={onCancel}>{cancelText}</AlertDialog.Cancel>
      {/if}
      <AlertDialog.Action onclick={onConfirm}>{confirmText}</AlertDialog.Action>
    </AlertDialog.Footer>
  </AlertDialog.Content>
</AlertDialog.Root>
