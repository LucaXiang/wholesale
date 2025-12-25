/**
 * 可复用的页面配置管理 hook (Svelte 5 Rune)
 * 自动处理 URL 参数和 localStorage 缓存的同步
 */

import { goto } from '$app/navigation';
import {
	loadPageConfig,
	savePageConfig,
	loadConfigFromURL,
	configToURLParams,
	mergeConfigs,
	type PageConfig
} from '$lib/utils/page-config';

interface UsePageConfigOptions {
	/** localStorage 存储的 key */
	pageKey: string;
	/** 默认配置 */
	defaultConfig: PageConfig;
	/** 当前页面的 URL 对象 (从 $page.url 获取) */
	pageUrl: URL;
	/** 路由路径 (如 '/app/suppliers') */
	basePath: string;
}

export function usePageConfig(options: UsePageConfigOptions) {
	const { pageKey, defaultConfig, pageUrl, basePath } = options;

	// 初始化配置
	const urlConfig = loadConfigFromURL(pageUrl.searchParams);
	const cachedConfig = loadPageConfig(pageKey);
	const initialConfig = mergeConfigs(urlConfig, cachedConfig, defaultConfig);

	// 响应式状态
	let currentPage = $state(initialConfig.page ?? 1);
	let pageSize = $state(initialConfig.pageSize ?? 10);
	let searchQuery = $state(initialConfig.searchQuery ?? '');
	let searchKey = $state(initialConfig.searchKey ?? 'all');
	let initialized = $state(true); // 已初始化

	// 同步到 URL 和 localStorage
	function sync(preserveParams?: Record<string, string>) {
		if (!initialized) return;

		const config: PageConfig = {
			page: currentPage,
			pageSize,
			searchQuery,
			searchKey
		};

		// 保存到 localStorage
		savePageConfig(pageKey, config);

		// 更新 URL
		const params = configToURLParams(config);

		// 保留额外参数（如 action=create）
		if (preserveParams) {
			Object.entries(preserveParams).forEach(([key, value]) => {
				params.set(key, value);
			});
		}

		const newUrl = params.toString() ? `${basePath}?${params.toString()}` : basePath;
		goto(newUrl, { replaceState: true, noScroll: true, keepFocus: true });
	}

	// 监听状态变化并自动同步
	$effect(() => {
		// 追踪这些值的变化
		currentPage;
		pageSize;
		searchQuery;
		searchKey;

		// 同步
		sync();
	});

	return {
		// 状态
		get currentPage() {
			return currentPage;
		},
		set currentPage(value: number) {
			currentPage = value;
		},
		get pageSize() {
			return pageSize;
		},
		set pageSize(value: number) {
			pageSize = value;
		},
		get searchQuery() {
			return searchQuery;
		},
		set searchQuery(value: string) {
			searchQuery = value;
		},
		get searchKey() {
			return searchKey;
		},
		set searchKey(value: string) {
			searchKey = value;
		},
		// 方法
		sync
	};
}
