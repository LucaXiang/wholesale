/**
 * Platform detection and runtime environment utilities
 * 平台检测和运行环境工具
 */

export type RuntimeEnvironment = "tauri" | "browser";

/**
 * Check if running in Tauri environment
 * 检测是否运行在 Tauri 环境中
 */
export function isTauri(): boolean {
	return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

/**
 * Get current runtime environment
 * 获取当前运行环境
 */
export function getRuntimeEnvironment(): RuntimeEnvironment {
	return isTauri() ? "tauri" : "browser";
}

/**
 * Check if a feature is available in current environment
 * 检查当前环境是否支持某个功能
 */
export function isFeatureAvailable(feature: PlatformFeature): boolean {
	const env = getRuntimeEnvironment();

	switch (feature) {
		// Native features only available in Tauri
		case "file-system":
		case "notifications":
		case "auto-update":
		case "offline-mode":
		case "native-dialogs":
			return env === "tauri";

		// Web features available in both
		case "api-access":
		case "local-storage":
		case "websockets":
			return true;

		default:
			return false;
	}
}

/**
 * Platform features enum
 * 平台功能枚举
 */
export type PlatformFeature =
	| "file-system" // 文件系统访问
	| "notifications" // 原生通知
	| "auto-update" // 自动更新
	| "offline-mode" // 离线模式
	| "native-dialogs" // 原生对话框
	| "api-access" // API 访问
	| "local-storage" // 本地存储
	| "websockets"; // WebSocket

/**
 * Get platform display name
 * 获取平台显示名称
 */
export function getPlatformName(): string {
	if (isTauri()) {
		return "桌面应用";
	}
	return "Web 浏览器";
}

/**
 * Platform capabilities
 * 平台能力信息
 */
export interface PlatformCapabilities {
	environment: RuntimeEnvironment;
	name: string;
	features: {
		fileSystem: boolean;
		notifications: boolean;
		autoUpdate: boolean;
		offlineMode: boolean;
		nativeDialogs: boolean;
	};
}

/**
 * Get current platform capabilities
 * 获取当前平台能力
 */
export function getPlatformCapabilities(): PlatformCapabilities {
	const env = getRuntimeEnvironment();
	const isTauriEnv = env === "tauri";

	return {
		environment: env,
		name: getPlatformName(),
		features: {
			fileSystem: isTauriEnv,
			notifications: isTauriEnv,
			autoUpdate: isTauriEnv,
			offlineMode: isTauriEnv,
			nativeDialogs: isTauriEnv,
		},
	};
}
