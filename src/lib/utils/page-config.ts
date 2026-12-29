/**
 * 页面配置缓存工具
 * 用于持久化保存用户的页面偏好设置（分页、搜索、列显示等）
 */

export interface PageConfig {
	page?: number;
	pageSize?: number;
	searchQuery?: string;
	searchKey?: string;
	// 可扩展：列可见性、排序等
	visibleColumns?: string[];
	sortKey?: string;
	sortOrder?: "asc" | "desc";
}

const CONFIG_PREFIX = "page_config_";

/**
 * 保存页面配置到 localStorage
 */
export function savePageConfig(pageKey: string, config: PageConfig): void {
	try {
		localStorage.setItem(CONFIG_PREFIX + pageKey, JSON.stringify(config));
	} catch (error) {
		console.warn("Failed to save page config:", error);
	}
}

/**
 * 从 localStorage 读取页面配置
 */
export function loadPageConfig(pageKey: string): PageConfig | null {
	try {
		const data = localStorage.getItem(CONFIG_PREFIX + pageKey);
		return data ? JSON.parse(data) : null;
	} catch (error) {
		console.warn("Failed to load page config:", error);
		return null;
	}
}

/**
 * 清除页面配置
 */
export function clearPageConfig(pageKey: string): void {
	try {
		localStorage.removeItem(CONFIG_PREFIX + pageKey);
	} catch (error) {
		console.warn("Failed to clear page config:", error);
	}
}

/**
 * 从 URL 搜索参数初始化配置
 */
export function loadConfigFromURL(searchParams: URLSearchParams): PageConfig {
	const config: PageConfig = {};

	const page = searchParams.get("page");
	if (page) config.page = parseInt(page, 10);

	const pageSize = searchParams.get("pageSize");
	if (pageSize) config.pageSize = parseInt(pageSize, 10);

	const searchQuery = searchParams.get("search");
	if (searchQuery) config.searchQuery = searchQuery;

	const searchKey = searchParams.get("searchKey");
	if (searchKey) config.searchKey = searchKey;

	const sortKey = searchParams.get("sortKey");
	if (sortKey) config.sortKey = sortKey;

	const sortOrder = searchParams.get("sortOrder");
	if (sortOrder === "asc" || sortOrder === "desc") config.sortOrder = sortOrder;

	return config;
}

/**
 * 将配置转换为 URL 搜索参数
 */
export function configToURLParams(config: PageConfig): URLSearchParams {
	const params = new URLSearchParams();

	if (config.page !== undefined && config.page !== 1) {
		params.set("page", config.page.toString());
	}
	if (config.pageSize !== undefined && config.pageSize !== 10) {
		params.set("pageSize", config.pageSize.toString());
	}
	if (config.searchQuery) {
		params.set("search", config.searchQuery);
	}
	if (config.searchKey && config.searchKey !== "all") {
		params.set("searchKey", config.searchKey);
	}
	if (config.sortKey) {
		params.set("sortKey", config.sortKey);
	}
	if (config.sortOrder) {
		params.set("sortOrder", config.sortOrder);
	}

	return params;
}

/**
 * 合并配置（优先级：urlConfig > cachedConfig > defaultConfig）
 */
export function mergeConfigs(
	urlConfig: PageConfig,
	cachedConfig: PageConfig | null,
	defaultConfig: PageConfig,
): PageConfig {
	return {
		...defaultConfig,
		...(cachedConfig || {}),
		...urlConfig,
	};
}
