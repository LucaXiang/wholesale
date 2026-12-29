/**
 * Error boundary utilities for global error handling
 */

import { logger } from "./logger";
import { messageBox } from "./message-box";

interface ErrorInfo {
	message: string;
	stack?: string;
	timestamp: string;
	url: string;
	userAgent: string;
}

class ErrorBoundary {
	private errorCache = new Map<string, number>();
	private cacheTimeout = 2000; // 2 seconds deduplication window

	/**
	 * Initialize global error handlers
	 */
	init() {
		// Handle uncaught errors
		window.addEventListener("error", (event) => {
			this.handleError(event.error || new Error(event.message), {
				source: "window.error",
				filename: event.filename,
				lineno: event.lineno,
				colno: event.colno,
			});
			event.preventDefault();
		});

		// Handle unhandled promise rejections
		window.addEventListener("unhandledrejection", (event) => {
			this.handleError(
				event.reason instanceof Error ? event.reason : new Error(String(event.reason)),
				{
					source: "unhandledrejection",
				},
			);
			event.preventDefault();
		});

		logger.info("Error boundary initialized");
	}

	/**
	 * Handle an error with deduplication
	 */
	handleError(error: Error, context?: Record<string, unknown>) {
		const errorKey = `${error.message}:${error.stack?.split("\n")[0]}`;

		// Check if we've seen this error recently
		const lastSeen = this.errorCache.get(errorKey);
		const now = Date.now();

		if (lastSeen && now - lastSeen < this.cacheTimeout) {
			// Skip duplicate error
			return;
		}

		// Update cache
		this.errorCache.set(errorKey, now);

		// Clean old cache entries
		setTimeout(() => {
			this.errorCache.delete(errorKey);
		}, this.cacheTimeout);

		// Log error
		logger.error(error.message, error, context);

		// Collect error info
		const errorInfo: ErrorInfo = {
			message: error.message,
			stack: error.stack,
			timestamp: new Date().toISOString(),
			url: window.location.href,
			userAgent: navigator.userAgent,
		};

		// Show user-friendly error message
		this.showUserError(error, errorInfo);

		// In production, you might want to send error to monitoring service
		// this.reportError(errorInfo);
	}

	/**
	 * Show user-friendly error message
	 */
	private showUserError(error: Error, _errorInfo: ErrorInfo) {
		let userMessage = "发生了一个错误";

		// Customize message based on error type
		if (error.message.includes("fetch")) {
			userMessage = "网络请求失败，请检查您的网络连接";
		} else if (error.message.includes("timeout")) {
			userMessage = "请求超时，请稍后重试";
		} else if (error.message.includes("authentication") || error.message.includes("401")) {
			userMessage = "登录已过期，请重新登录";
		} else if (error.message.includes("permission") || error.message.includes("403")) {
			userMessage = "您没有权限执行此操作";
		} else if (error.message.includes("not found") || error.message.includes("404")) {
			userMessage = "请求的资源不存在";
		}

		// Show toast notification
		messageBox.toast.error(`${userMessage}: ${error.message}`);
	}

	/**
	 * Report error to monitoring service (placeholder)
	 */
	private reportError(_errorInfo: ErrorInfo) {
		// TODO: Implement error reporting to service like Sentry, LogRocket, etc.
		// Example:
		// fetch('/api/errors', {
		//   method: 'POST',
		//   body: JSON.stringify(errorInfo),
		// });
	}

	/**
	 * Manually report an error
	 */
	captureError(error: Error, context?: Record<string, unknown>) {
		this.handleError(error, context);
	}

	/**
	 * Create an error boundary wrapper for async functions
	 */
	wrap<A extends unknown[], R>(fn: (...args: A) => Promise<R>, context?: Record<string, unknown>) {
		return async (...args: A) => {
			try {
				return await fn(...args);
			} catch (error) {
				this.handleError(error instanceof Error ? error : new Error(String(error)), context);
				throw error;
			}
		};
	}
}

// Export singleton instance
export const errorBoundary = new ErrorBoundary();

// Export to window for debugging
if (typeof window !== "undefined") {
	Object.assign(window, { __errorBoundary: errorBoundary });
}
