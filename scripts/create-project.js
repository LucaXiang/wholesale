#!/usr/bin/env node
/**
 * 项目模板初始化脚本
 * 用于从模板快速创建新项目
 */

import { readFileSync, writeFileSync, existsSync, mkdirSync, readdirSync, copyFileSync } from "fs";
import { join, dirname } from "path";
import { fileURLToPath } from "url";
import readline from "readline";
import { randomBytes } from "node:crypto";

const __filename = fileURLToPath(import.meta.url);
const __dirname = dirname(__filename);

const rl = readline.createInterface({
	input: process.stdin,
	output: process.stdout,
});

function question(query) {
	return new Promise((resolve) => rl.question(query, resolve));
}

function replaceInFile(filePath, replacements) {
	if (!existsSync(filePath)) return;

	let content = readFileSync(filePath, "utf-8");

	for (const [search, replace] of Object.entries(replacements)) {
		const regex = new RegExp(search, "g");
		content = content.replace(regex, replace);
	}

	writeFileSync(filePath, content, "utf-8");
}

function copyDir(src, dest, target = dest) {
	if (!existsSync(dest)) {
		mkdirSync(dest, { recursive: true });
	}

	const entries = readdirSync(src, { withFileTypes: true });

	for (const entry of entries) {
		const srcPath = join(src, entry.name);
		const destPath = join(dest, entry.name);

		// 跳过这些目录
		if (
			srcPath === target ||
			entry.isSymbolicLink() ||
			[
				"node_modules",
				"target",
				"dist",
				"build",
				".git",
				".svelte-kit",
				".DS_Store",
				"gen",
			].includes(entry.name) ||
			(entry.name.startsWith(".env") && !entry.name.endsWith(".example")) ||
			/\.(?:pem|p12|pfx|key|log|local|db|sqlite|bak)$/i.test(entry.name)
		) {
			continue;
		}

		if (entry.isDirectory()) {
			copyDir(srcPath, destPath, target);
		} else {
			copyFileSync(srcPath, destPath);
		}
	}
}

async function main() {
	console.log("");
	console.log("🚀 Crab Retail Template - 项目初始化向导");
	console.log("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
	console.log("");

	// 询问项目信息
	const projectName = await question("📦 项目名称 (英文，小写，使用-分隔): ");
	const projectDisplayName = await question("📝 项目显示名称 (中文): ");
	const projectDescription = await question("📋 项目描述: ");
	const author = await question("👤 作者: ");
	const dbName =
		(await question("🗄️  数据库名称 (默认: " + projectName.replace(/-/g, "_") + "): ")) ||
		projectName.replace(/-/g, "_");
	const dbUser =
		(await question("👤 数据库用户名 (默认: " + dbName + "_user): ")) || dbName + "_user";
	if (
		!/^[a-z][a-z0-9-]*$/.test(projectName) ||
		![dbName, dbUser].every((name) => /^[a-z][a-z0-9_]*$/.test(name))
	) {
		throw new Error("请检查项目名和数据库标识符");
	}
	const dbPassword = randomBytes(24).toString("hex");

	console.log("");
	console.log("📋 配置信息：");
	console.log("   项目名称:", projectName);
	console.log("   显示名称:", projectDisplayName);
	console.log("   描述:", projectDescription);
	console.log("   作者:", author);
	console.log("   数据库:", dbName);
	console.log("   数据库用户:", dbUser);
	console.log("");

	const confirm = await question("确认创建项目？(y/N) ");

	if (confirm.toLowerCase() !== "y") {
		console.log("❌ 已取消");
		rl.close();
		process.exit(0);
	}

	console.log("");
	console.log("🔧 开始创建项目...");

	const templateRoot = join(__dirname, "..");
	const targetDir = join(process.cwd(), projectName);

	if (existsSync(targetDir)) {
		console.log("❌ 目录已存在:", targetDir);
		rl.close();
		process.exit(1);
	}

	// 复制项目文件
	console.log("📁 复制项目文件...");
	copyDir(templateRoot, targetDir);

	// 替换文件内容
	console.log("✏️  更新项目配置...");

	const replacements = { crab_user: dbUser, crab_retail: dbName };
	const updateJson = (file, apply) => {
		const path = join(targetDir, file);
		const data = JSON.parse(readFileSync(path, "utf8"));
		apply(data);
		writeFileSync(path, JSON.stringify(data, null, "\t") + "\n");
	};
	updateJson("package.json", (data) =>
		Object.assign(data, { name: projectName, description: projectDescription, author }),
	);
	updateJson("src-tauri/tauri.conf.json", (data) => {
		data.productName = projectName;
		data.identifier = "com.example." + projectName;
		data.app.windows[0].title = projectDisplayName;
	});
	for (const file of ["docker-compose.yml", "README.md"])
		replaceInFile(join(targetDir, file), replacements);
	// Credentials belong only in the ignored local environment file.
	writeFileSync(
		join(targetDir, ".env"),
		[
			"POSTGRES_PASSWORD=" + dbPassword,
			"DATABASE_URL=postgresql://" + dbUser + ":" + dbPassword + "@127.0.0.1:5432/" + dbName,
			"JWT_SECRET=" + randomBytes(32).toString("hex"),
			"BOOTSTRAP_ADMIN_PASSWORD=" + randomBytes(16).toString("hex"),
			"",
		].join("\n"),
		{ flag: "wx", mode: 0o600 },
	);

	console.log("");
	console.log("✅ 项目创建成功！");
	console.log("");
	console.log("📚 下一步：");
	console.log("");
	console.log(`   cd ${projectName}`);
	console.log("   pnpm install");
	console.log("   docker compose up -d --wait");
	console.log("   首次管理员密码见本地 .env，初始化后移除 BOOTSTRAP_ADMIN_PASSWORD");
	console.log("   pnpm dev");
	console.log("");
	console.log("📖 详细文档请查看: ./docs/QUICK_START.md");
	console.log("");

	rl.close();
}

main().catch((error) => {
	console.error("❌ Error:", error);
	rl.close();
	process.exit(1);
});
