export type InvokeArgs = Record<string, unknown> | undefined;

export class AppError extends Error {
	code?: string;

	constructor(message: string, opts?: { code?: string; cause?: unknown }) {
		super(message);
		this.name = "AppError";
		this.code = opts?.code;
		if (opts?.cause) (this as { cause?: unknown }).cause = opts.cause;
	}
}

function normalizeError(err: unknown): AppError {
	if (err instanceof AppError) return err;
	if (err instanceof Error) return new AppError(err.message, { cause: err });
	if (typeof err === "string") return new AppError(err);

	try {
		return new AppError(JSON.stringify(err));
	} catch {
		return new AppError("Unknown error", { cause: err });
	}
}

export async function invokeCommand<T>(command: string, args?: InvokeArgs): Promise<T> {
	try {
		const mod = await import("@tauri-apps/api/core");
		return await mod.invoke<T>(command, args);
	} catch (err) {
		throw normalizeError(err);
	}
}
