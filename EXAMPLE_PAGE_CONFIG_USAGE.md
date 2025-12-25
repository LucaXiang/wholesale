# 页面配置管理使用指南

## 功能说明

自动处理页面状态（分页、搜索等）的 URL 同步和 localStorage 缓存：
- URL 参数优先（支持分享链接）
- 自动缓存到 localStorage（记住用户偏好）
- 状态变化自动同步

## 使用方法

### 方法 1：使用 `usePageConfig` Hook（推荐新页面）

适用于新建的简单页面：

```svelte
<script lang="ts">
	import { page } from '$app/stores';
	import { usePageConfig } from '$lib/hooks/usePageConfig.svelte';

	// 初始化配置管理
	const config = usePageConfig({
		pageKey: 'products', // localStorage key
		basePath: '/app/products', // 路由路径
		pageUrl: $page.url, // 当前 URL
		defaultConfig: {
			page: 1,
			pageSize: 10,
			searchQuery: '',
			searchKey: 'all'
		}
	});

	// 直接使用响应式状态
	let { currentPage, pageSize, searchQuery, searchKey } = config;

	// 在需要时手动同步（保留额外参数）
	function openCreateModal() {
		config.sync({ action: 'create' });
	}
</script>

<DataTable
	bind:page={config.currentPage}
	bind:pageSize={config.pageSize}
/>
```

### 方法 2：手动集成（适用于复杂页面）

如当前的 `suppliers/+page.svelte`，直接使用工具函数：

```svelte
<script lang="ts">
	import { page } from '$app/stores';
	import { goto } from '$app/navigation';
	import {
		loadPageConfig,
		savePageConfig,
		loadConfigFromURL,
		configToURLParams,
		mergeConfigs
	} from '$lib/utils/page-config';

	const PAGE_KEY = 'products';
	const defaultConfig = { page: 1, pageSize: 10, searchQuery: '', searchKey: 'all' };

	let currentPage = $state(1);
	let pageSize = $state(10);
	let searchQuery = $state('');
	let searchKey = $state('all');
	let initialized = $state(false);

	// 初始化
	function initializeConfig() {
		const urlConfig = loadConfigFromURL($page.url.searchParams);
		const cachedConfig = loadPageConfig(PAGE_KEY);
		const config = mergeConfigs(urlConfig, cachedConfig, defaultConfig);

		currentPage = config.page ?? 1;
		pageSize = config.pageSize ?? 10;
		searchQuery = config.searchQuery ?? '';
		searchKey = config.searchKey ?? 'all';
		initialized = true;
	}

	// 同步
	function syncConfig() {
		if (!initialized) return;
		const config = { page: currentPage, pageSize, searchQuery, searchKey };
		savePageConfig(PAGE_KEY, config);

		const params = configToURLParams(config);
		const newUrl = params.toString() ? `/app/products?${params}` : '/app/products';
		goto(newUrl, { replaceState: true, noScroll: true, keepFocus: true });
	}

	// 监听变化
	$effect(() => {
		currentPage; pageSize; searchQuery; searchKey;
		syncConfig();
	});

	onMount(() => {
		initializeConfig();
	});
</script>
```

## 可缓存的配置项

支持的配置项（`PageConfig` 接口）：
- `page`: 当前页码
- `pageSize`: 每页数量
- `searchQuery`: 搜索关键词
- `searchKey`: 搜索字段
- `visibleColumns`: 可见列（需扩展实现）
- `sortKey`: 排序字段（需扩展实现）
- `sortOrder`: 排序方向（需扩展实现）

## 如何应用到其他页面

1. **商品管理** (`/app/products`)：复制 suppliers 的逻辑，修改 `PAGE_KEY = 'products'`
2. **库存管理** (`/app/inventory`)：`PAGE_KEY = 'inventory'`
3. **客户管理** (`/app/customers`)：`PAGE_KEY = 'customers'`
4. **订单管理** (`/app/orders`)：`PAGE_KEY = 'orders'`

每个页面独立缓存，互不影响。
