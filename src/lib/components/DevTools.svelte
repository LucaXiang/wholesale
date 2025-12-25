<script lang="ts">
	import { onMount } from 'svelte';
	import { logger } from '$lib/utils/logger';
	import { auth } from '$lib/auth/auth';

	let isOpen = $state(false);
	let activeTab = $state<'logs' | 'auth' | 'performance'>('logs');
	let logs = $state<any[]>([]);

	// Only show in development mode
	const isDev = import.meta.env.DEV;

	onMount(() => {
		if (!isDev) return;

		// Keyboard shortcut: Ctrl/Cmd + Shift + D
		const handleKeyDown = (e: KeyboardEvent) => {
			if ((e.ctrlKey || e.metaKey) && e.shiftKey && e.key === 'D') {
				e.preventDefault();
				isOpen = !isOpen;
			}
		};

		window.addEventListener('keydown', handleKeyDown);
		return () => window.removeEventListener('keydown', handleKeyDown);
	});

	function refreshLogs() {
		logs = logger.getRecentLogs(100);
	}

	function clearLogs() {
		logger.clearLogs();
		logs = [];
	}

	function downloadLogs() {
		const data = logger.exportLogs();
		const blob = new Blob([data], { type: 'application/json' });
		const url = URL.createObjectURL(blob);
		const a = document.createElement('a');
		a.href = url;
		a.download = `logs-${new Date().toISOString()}.json`;
		a.click();
		URL.revokeObjectURL(url);
	}

	function copyAuthToken() {
		const token = localStorage.getItem('auth_token');
		if (token) {
			navigator.clipboard.writeText(token);
			alert('Token copied to clipboard');
		}
	}

	$effect(() => {
		if (isOpen && activeTab === 'logs') {
			refreshLogs();
		}
	});
</script>

{#if isDev}
	<!-- Toggle button -->
	<button
		onclick={() => (isOpen = !isOpen)}
		class="fixed bottom-4 right-4 z-50 rounded-full bg-gray-800 p-3 text-white shadow-lg hover:bg-gray-700"
		title="DevTools (Ctrl+Shift+D)"
	>
		🛠️
	</button>

	<!-- DevTools panel -->
	{#if isOpen}
		<div
			class="fixed bottom-20 right-4 z-50 h-[500px] w-[600px] overflow-hidden rounded-lg border border-gray-300 bg-white shadow-2xl"
		>
			<!-- Header -->
			<div class="flex items-center justify-between border-b bg-gray-100 px-4 py-2">
				<h3 class="font-semibold">开发工具</h3>
				<button onclick={() => (isOpen = false)} class="text-gray-600 hover:text-gray-900">
					✕
				</button>
			</div>

			<!-- Tabs -->
			<div class="flex border-b bg-gray-50">
				<button
					onclick={() => (activeTab = 'logs')}
					class="px-4 py-2 {activeTab === 'logs'
						? 'border-b-2 border-blue-500 bg-white'
						: 'hover:bg-gray-100'}"
				>
					日志
				</button>
				<button
					onclick={() => (activeTab = 'auth')}
					class="px-4 py-2 {activeTab === 'auth'
						? 'border-b-2 border-blue-500 bg-white'
						: 'hover:bg-gray-100'}"
				>
					认证
				</button>
				<button
					onclick={() => (activeTab = 'performance')}
					class="px-4 py-2 {activeTab === 'performance'
						? 'border-b-2 border-blue-500 bg-white'
						: 'hover:bg-gray-100'}"
				>
					性能
				</button>
			</div>

			<!-- Content -->
			<div class="h-[calc(100%-100px)] overflow-y-auto p-4">
				{#if activeTab === 'logs'}
					<div class="space-y-2">
						<div class="flex gap-2">
							<button
								onclick={refreshLogs}
								class="rounded bg-blue-500 px-3 py-1 text-sm text-white hover:bg-blue-600"
							>
								刷新
							</button>
							<button
								onclick={clearLogs}
								class="rounded bg-red-500 px-3 py-1 text-sm text-white hover:bg-red-600"
							>
								清空
							</button>
							<button
								onclick={downloadLogs}
								class="rounded bg-green-500 px-3 py-1 text-sm text-white hover:bg-green-600"
							>
								下载
							</button>
						</div>

						<div class="space-y-1 font-mono text-xs">
							{#each logs as log}
								<div
									class="rounded border p-2 {log.level === 'ERROR'
										? 'border-red-300 bg-red-50'
										: log.level === 'WARN'
											? 'border-yellow-300 bg-yellow-50'
											: 'border-gray-200 bg-gray-50'}"
								>
									<div class="flex items-center gap-2">
										<span class="text-gray-500">{log.timestamp}</span>
										<span
											class="rounded px-1 {log.level === 'ERROR'
												? 'bg-red-200 text-red-800'
												: log.level === 'WARN'
													? 'bg-yellow-200 text-yellow-800'
													: 'bg-blue-200 text-blue-800'}"
										>
											{log.level}
										</span>
									</div>
									<div class="mt-1">{log.message}</div>
									{#if log.context}
										<pre class="mt-1 text-gray-600">{JSON.stringify(log.context, null, 2)}</pre>
									{/if}
									{#if log.error}
										<pre class="mt-1 text-red-600">{log.error.stack}</pre>
									{/if}
								</div>
							{/each}
						</div>
					</div>
				{:else if activeTab === 'auth'}
					<div class="space-y-4">
						<div>
							<h4 class="mb-2 font-semibold">认证状态</h4>
							<div class="space-y-2 rounded bg-gray-50 p-3 font-mono text-sm">
								<div>
									<span class="font-semibold">登录状态:</span>
									{$auth.isLoggedIn ? '✅ 已登录' : '❌ 未登录'}
								</div>
								<div>
									<span class="font-semibold">权限:</span>
									{JSON.stringify($auth.permissions)}
								</div>
								<div>
									<span class="font-semibold">Token:</span>
									<button
										onclick={copyAuthToken}
										class="ml-2 rounded bg-blue-500 px-2 py-1 text-xs text-white hover:bg-blue-600"
									>
										复制
									</button>
								</div>
							</div>
						</div>

						<div>
							<h4 class="mb-2 font-semibold">LocalStorage</h4>
							<pre class="rounded bg-gray-50 p-3 text-xs">{JSON.stringify(
									{
										auth_token: localStorage.getItem('auth_token')
											? '*** (已设置)'
											: '未设置',
										auth_permissions: localStorage.getItem('auth_permissions'),
									},
									null,
									2
								)}</pre>
						</div>
					</div>
				{:else if activeTab === 'performance'}
					<div class="space-y-4">
						<div>
							<h4 class="mb-2 font-semibold">页面性能</h4>
							<div class="space-y-2 rounded bg-gray-50 p-3 text-sm">
								<div>
									<span class="font-semibold">User Agent:</span>
									{navigator.userAgent}
								</div>
								<div>
									<span class="font-semibold">内存使用:</span>
									{(performance as any).memory
										? `${((performance as any).memory.usedJSHeapSize / 1024 / 1024).toFixed(2)} MB`
										: 'N/A'}
								</div>
								<div>
									<span class="font-semibold">当前 URL:</span>
									{window.location.href}
								</div>
							</div>
						</div>

						<div>
							<h4 class="mb-2 font-semibold">环境变量</h4>
							<pre class="rounded bg-gray-50 p-3 text-xs">{JSON.stringify(
									{
										DEV: import.meta.env.DEV,
										PROD: import.meta.env.PROD,
										MODE: import.meta.env.MODE,
									},
									null,
									2
								)}</pre>
						</div>
					</div>
				{/if}
			</div>
		</div>
	{/if}
{/if}
