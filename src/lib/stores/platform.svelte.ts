/**
 * Platform store - Reactive platform detection
 * 平台状态管理 - 响应式平台检测
 */

import {
	getRuntimeEnvironment,
	getPlatformCapabilities,
	isFeatureAvailable,
	type RuntimeEnvironment,
	type PlatformCapabilities,
	type PlatformFeature,
} from "#lib/utils/platform.ts";

class PlatformStore {
	environment: RuntimeEnvironment = $state(getRuntimeEnvironment());
	capabilities: PlatformCapabilities = $state(getPlatformCapabilities());

	/**
	 * Check if running in Tauri
	 */
	get isTauri(): boolean {
		return this.environment === "tauri";
	}

	/**
	 * Check if running in browser
	 */
	get isBrowser(): boolean {
		return this.environment === "browser";
	}

	/**
	 * Check if a feature is available
	 */
	hasFeature(feature: PlatformFeature): boolean {
		return isFeatureAvailable(feature);
	}

	/**
	 * Get environment display name
	 */
	get displayName(): string {
		return this.capabilities.name;
	}
}

// Export singleton instance
export const platform = new PlatformStore();
