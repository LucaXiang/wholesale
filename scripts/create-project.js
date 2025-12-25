#!/usr/bin/env node
/**
 * 项目模板初始化脚本
 * 用于从模板快速创建新项目
 */

import { readFileSync, writeFileSync, existsSync, mkdirSync, readdirSync, statSync, copyFileSync } from 'fs';
import { join, dirname } from 'path';
import { fileURLToPath } from 'url';
import readline from 'readline';

const __filename = fileURLToPath(import.meta.url);
const __dirname = dirname(__filename);

const rl = readline.createInterface({
  input: process.stdin,
  output: process.stdout
});

function question(query) {
  return new Promise((resolve) => rl.question(query, resolve));
}

function replaceInFile(filePath, replacements) {
  if (!existsSync(filePath)) return;

  let content = readFileSync(filePath, 'utf-8');

  for (const [search, replace] of Object.entries(replacements)) {
    const regex = new RegExp(search, 'g');
    content = content.replace(regex, replace);
  }

  writeFileSync(filePath, content, 'utf-8');
}

function copyDir(src, dest) {
  if (!existsSync(dest)) {
    mkdirSync(dest, { recursive: true });
  }

  const entries = readdirSync(src, { withFileTypes: true });

  for (const entry of entries) {
    const srcPath = join(src, entry.name);
    const destPath = join(dest, entry.name);

    // 跳过这些目录
    if (['node_modules', 'target', 'dist', '.git'].includes(entry.name)) {
      continue;
    }

    if (entry.isDirectory()) {
      copyDir(srcPath, destPath);
    } else {
      copyFileSync(srcPath, destPath);
    }
  }
}

async function main() {
  console.log('');
  console.log('🚀 Crab Wholesale Template - 项目初始化向导');
  console.log('━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━');
  console.log('');

  // 询问项目信息
  const projectName = await question('📦 项目名称 (英文，小写，使用-分隔): ');
  const projectDisplayName = await question('📝 项目显示名称 (中文): ');
  const projectDescription = await question('📋 项目描述: ');
  const author = await question('👤 作者: ');
  const dbName = await question('🗄️  数据库名称 (默认: ' + projectName.replace(/-/g, '_') + '): ') || projectName.replace(/-/g, '_');
  const dbUser = await question('👤 数据库用户名 (默认: ' + dbName + '_user): ') || dbName + '_user';
  const dbPassword = await question('🔒 数据库密码 (默认: ' + dbName + '_password): ') || dbName + '_password';

  console.log('');
  console.log('📋 配置信息：');
  console.log('   项目名称:', projectName);
  console.log('   显示名称:', projectDisplayName);
  console.log('   描述:', projectDescription);
  console.log('   作者:', author);
  console.log('   数据库:', dbName);
  console.log('   数据库用户:', dbUser);
  console.log('');

  const confirm = await question('确认创建项目？(y/N) ');

  if (confirm.toLowerCase() !== 'y') {
    console.log('❌ 已取消');
    rl.close();
    process.exit(0);
  }

  console.log('');
  console.log('🔧 开始创建项目...');

  const templateRoot = join(__dirname, '..');
  const targetDir = join(process.cwd(), projectName);

  if (existsSync(targetDir)) {
    console.log('❌ 目录已存在:', targetDir);
    rl.close();
    process.exit(1);
  }

  // 复制项目文件
  console.log('📁 复制项目文件...');
  copyDir(templateRoot, targetDir);

  // 替换文件内容
  console.log('✏️  更新项目配置...');

  const replacements = {
    'crab-wholsale': projectName,
    'crab_wholsale': projectName.replace(/-/g, '_'),
    'Crab Wholesale': projectDisplayName,
    'crab_user': dbUser,
    'crab_password': dbPassword,
    'crab_wholesale': dbName,
    '批发管理系统': projectDescription,
  };

  // 更新 package.json
  replaceInFile(join(targetDir, 'package.json'), {
    ...replacements,
    '"version": "0.1.0"': '"version": "0.0.1"',
    '"description": ""': `"description": "${projectDescription}"`,
    '"license": "MIT"': `"license": "MIT",\n  "author": "${author}"`,
  });

  // 更新 Cargo.toml
  replaceInFile(join(targetDir, 'Cargo.toml'), replacements);
  replaceInFile(join(targetDir, 'src-tauri/Cargo.toml'), replacements);
  replaceInFile(join(targetDir, 'api-server/Cargo.toml'), replacements);

  // 更新 tauri.conf.json
  replaceInFile(join(targetDir, 'src-tauri/tauri.conf.json'), replacements);

  // 更新 docker-compose.yml
  replaceInFile(join(targetDir, 'docker-compose.yml'), replacements);

  // 更新 .env 文件
  replaceInFile(join(targetDir, 'api-server/.env.example'), replacements);
  replaceInFile(join(targetDir, '.env.example'), replacements);

  // 更新 README.md
  replaceInFile(join(targetDir, 'README.md'), {
    ...replacements,
    'git clone <repository-url>': `git clone <your-repository-url>\ncd ${projectName}`,
  });

  console.log('');
  console.log('✅ 项目创建成功！');
  console.log('');
  console.log('📚 下一步：');
  console.log('');
  console.log(`   cd ${projectName}`);
  console.log('   pnpm install');
  console.log('   docker-compose up -d');
  console.log('   cd api-server && sqlx migrate run && cd ..');
  console.log('   pnpm dev');
  console.log('');
  console.log('📖 详细文档请查看: ./QUICK_START.md');
  console.log('');

  rl.close();
}

main().catch((error) => {
  console.error('❌ Error:', error);
  rl.close();
  process.exit(1);
});
