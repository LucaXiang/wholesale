#!/usr/bin/env node
import { spawn } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { parseEnv } from "node:util";
import { fileURLToPath } from "node:url";
import { join } from "node:path";

const root = fileURLToPath(new URL("../", import.meta.url));
const mode = process.argv[2] ?? "full";
if (!["full", "web", "api"].includes(mode)) throw new Error("启动模式应为 full、web 或 api");

function readConfig(path) {
	const file = join(root, path);
	return existsSync(file) ? parseEnv(readFileSync(file, "utf8")) : {};
}

const children = new Set();
let stopping = false;
function stop(code) {
	if (stopping) return;
	stopping = true;
	process.exitCode = code;
	for (const child of children) child.kill("SIGTERM");
}
process.once("SIGINT", () => stop(130));
process.once("SIGTERM", () => stop(143));

function start(cmd, args, env) {
	const child = spawn(cmd, args, { cwd: root, env, stdio: "inherit" });
	children.add(child);
	child.once("error", (err) => {
		console.error(err.message);
		stop(1);
	});
	child.once("exit", (code) => {
		children.delete(child);
		stop(code ?? 1);
	});
}

const config = { ...readConfig(".env"), ...process.env };
if (mode !== "web") start("cargo", ["run", "--locked", "-p", "api-server"], config);
if (mode !== "api") {
	const env = { ...process.env };
	for (const key of ["DATABASE_URL", "BOOTSTRAP_ADMIN_PASSWORD", "JWT_SECRET"]) delete env[key];
	if (mode === "full") {
		const host = config.SERVER_HOST === "0.0.0.0" ? "127.0.0.1" : config.SERVER_HOST || "127.0.0.1";
		env.VITE_API_URL ??= `http://${host}:${config.SERVER_PORT || 3000}/api`;
	}
	start(
		process.execPath,
		[join(root, "node_modules/vite/bin/vite.js"), "dev", ...process.argv.slice(3)],
		env,
	);
}
