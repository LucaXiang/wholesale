<script lang="ts">
	import { X } from '@lucide/svelte';

	interface Props {
		isOpen?: boolean;
		title?: string;
		size?: 'sm' | 'md' | 'lg' | 'xl' | 'full';
		showCloseButton?: boolean;
		closeOnClickOutside?: boolean;
		closeOnEscape?: boolean;
		children?: import('svelte').Snippet;
	}

	let {
		isOpen = $bindable(false),
		title = '',
		size = 'md',
		showCloseButton = true,
		closeOnClickOutside = true,
		closeOnEscape = true,
		children
	}: Props = $props();

	const sizeClasses = {
		sm: 'max-w-sm',
		md: 'max-w-2xl',
		lg: 'max-w-4xl',
		xl: 'max-w-6xl',
		full: 'max-w-full mx-4'
	};

	function handleClose() {
		isOpen = false;
	}

	function handleBackdropClick() {
		if (closeOnClickOutside) {
			handleClose();
		}
	}

	function handleKeydown(event: KeyboardEvent) {
		if (closeOnEscape && event.key === 'Escape' && isOpen) {
			handleClose();
		}
	}
</script>

<svelte:window onkeydown={handleKeydown} />

{#if isOpen}
	<div class="fixed inset-0 z-50 flex items-center justify-center">
		<!-- 背景遮罩 -->
		<div
			class="absolute inset-0 bg-black/50 backdrop-blur-sm transition-opacity"
			onclick={handleBackdropClick}
			onkeydown={(e) => e.key === 'Enter' && handleBackdropClick()}
			role="button"
			tabindex="0"
			aria-label="关闭对话框"
		></div>

		<!-- Modal 内容 -->
		<div
			class={`relative bg-white dark:bg-gray-800 rounded-2xl shadow-2xl w-full ${sizeClasses[size]} max-h-[90vh] flex flex-col z-10 animate-modal-fade-in`}
		>
			<!-- Header -->
			{#if title || showCloseButton}
				<div
					class="flex items-center justify-between px-6 py-4 border-b border-gray-200 dark:border-gray-700"
				>
					<h2 class="text-xl font-bold text-slate-800 dark:text-slate-200">{title}</h2>
					{#if showCloseButton}
						<button
							onclick={handleClose}
							class="p-2 text-slate-400 hover:text-slate-600 dark:hover:text-slate-300 hover:bg-gray-100 dark:hover:bg-gray-700 rounded-lg transition-colors"
							aria-label="关闭"
						>
							<X size={20} />
						</button>
					{/if}
				</div>
			{/if}

			<!-- Body -->
			<div class="flex-1 overflow-y-auto px-6 py-4">
				{@render children?.()}
			</div>
		</div>
	</div>
{/if}

<style>
	@keyframes modal-fade-in {
		from {
			opacity: 0;
			transform: scale(0.95);
		}
		to {
			opacity: 1;
			transform: scale(1);
		}
	}

	.animate-modal-fade-in {
		animation: modal-fade-in 0.2s ease-out;
	}
</style>
