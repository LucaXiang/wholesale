/**
 * Frontend logging utility
 * Provides structured logging with different levels
 */

export enum LogLevel {
	DEBUG = 0,
	INFO = 1,
	WARN = 2,
	ERROR = 3,
}

interface LogEntry {
	timestamp: string;
	level: string;
	message: string;
	context?: Record<string, unknown>;
	error?: Error;
}

class Logger {
	private level: LogLevel = LogLevel.INFO;
	private logs: LogEntry[] = [];
	private maxLogs = 1000; // Keep last 1000 logs in memory

	constructor() {
		// Set log level from environment or default to INFO
		const envLevel = import.meta.env.VITE_LOG_LEVEL;
		if (envLevel) {
			this.setLevel(envLevel);
		}
	}

	setLevel(level: string | LogLevel) {
		if (typeof level === "string") {
			const upperLevel = level.toUpperCase();
			this.level = LogLevel[upperLevel as keyof typeof LogLevel] ?? LogLevel.INFO;
		} else {
			this.level = level;
		}
	}

	private shouldLog(level: LogLevel): boolean {
		return level >= this.level;
	}

	private log(level: LogLevel, message: string, context?: Record<string, unknown>, error?: Error) {
		if (!this.shouldLog(level)) return;

		const entry: LogEntry = {
			timestamp: new Date().toISOString(),
			level: LogLevel[level],
			message,
			context,
			error,
		};

		// Add to in-memory logs
		this.logs.push(entry);
		if (this.logs.length > this.maxLogs) {
			this.logs.shift(); // Remove oldest log
		}

		// Console output with appropriate method
		const consoleMessage = `[${entry.timestamp}] ${entry.level}: ${message}`;
		switch (level) {
			case LogLevel.DEBUG:
				console.debug(consoleMessage, context || "");
				break;
			case LogLevel.INFO:
				console.info(consoleMessage, context || "");
				break;
			case LogLevel.WARN:
				console.warn(consoleMessage, context || "");
				break;
			case LogLevel.ERROR:
				console.error(consoleMessage, context || "", error || "");
				break;
		}
	}

	debug(message: string, context?: Record<string, unknown>) {
		this.log(LogLevel.DEBUG, message, context);
	}

	info(message: string, context?: Record<string, unknown>) {
		this.log(LogLevel.INFO, message, context);
	}

	warn(message: string, context?: Record<string, unknown>) {
		this.log(LogLevel.WARN, message, context);
	}

	error(message: string, error?: Error, context?: Record<string, unknown>) {
		this.log(LogLevel.ERROR, message, context, error);
	}

	/**
	 * Get recent logs (useful for debugging or error reporting)
	 */
	getRecentLogs(count = 100): LogEntry[] {
		return this.logs.slice(-count);
	}

	/**
	 * Export logs as JSON string
	 */
	exportLogs(): string {
		return JSON.stringify(this.logs, null, 2);
	}

	/**
	 * Clear all logs
	 */
	clearLogs() {
		this.logs = [];
	}
}

// Export singleton instance
export const logger = new Logger();

// Also export to window for debugging in browser console
if (typeof window !== "undefined") {
	Object.assign(window, { __logger: logger });
}
