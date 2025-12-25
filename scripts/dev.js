#!/usr/bin/env node
/**
 * 跨平台开发服务器启动脚本
 * 支持 Windows, macOS, Linux
 */

import { spawn } from 'child_process';
import { fileURLToPath } from 'url';
import { dirname, join } from 'path';
import { existsSync, readFileSync } from 'fs';
import http from 'http';

const __filename = fileURLToPath(import.meta.url);
const __dirname = dirname(__filename);
const PROJECT_ROOT = join(__dirname, '..');
const API_DIR = join(PROJECT_ROOT, 'api-server');

const colors = {
  reset: '\x1b[0m',
  cyan: '\x1b[36m',
  magenta: '\x1b[35m',
  green: '\x1b[32m',
  yellow: '\x1b[33m',
  red: '\x1b[31m',
};

function log(color, prefix, message) {
  console.log(`${color}[${prefix}]${colors.reset} ${message}`);
}

function checkFileExists(filePath) {
  return existsSync(filePath);
}

/**
 * Load .env file and parse environment variables
 */
function loadEnvFile(filePath) {
  if (!existsSync(filePath)) {
    return {};
  }

  const content = readFileSync(filePath, 'utf-8');
  const env = {};

  content.split('\n').forEach((line) => {
    // Skip comments and empty lines
    line = line.trim();
    if (!line || line.startsWith('#')) {
      return;
    }

    // Parse KEY=VALUE
    const match = line.match(/^([^=]+)=(.*)$/);
    if (match) {
      const key = match[1].trim();
      let value = match[2].trim();

      // Remove inline comments
      const commentIndex = value.indexOf('#');
      if (commentIndex !== -1) {
        value = value.substring(0, commentIndex).trim();
      }

      // Remove quotes if present
      if ((value.startsWith('"') && value.endsWith('"')) ||
          (value.startsWith("'") && value.endsWith("'"))) {
        value = value.slice(1, -1);
      }

      env[key] = value;
    }
  });

  return env;
}

async function checkApiHealth() {
  try {
    return new Promise((resolve) => {
      const req = http.get('http://localhost:3000/api/health', (res) => {
        resolve(res.statusCode === 200);
      });
      req.on('error', () => resolve(false));
      req.setTimeout(2000, () => {
        req.destroy();
        resolve(false);
      });
    });
  } catch {
    return false;
  }
}

function spawnProcess(command, args, options, prefix, color, onError) {
  const proc = spawn(command, args, {
    ...options,
    stdio: 'pipe',
    shell: true,
  });

  proc.stdout.on('data', (data) => {
    const lines = data.toString().split('\n').filter(Boolean);
    lines.forEach((line) => log(color, prefix, line));
  });

  proc.stderr.on('data', (data) => {
    const lines = data.toString().split('\n').filter(Boolean);
    lines.forEach((line) => log(colors.red, prefix, line));
  });

  proc.on('close', (code) => {
    if (code !== 0 && code !== null) {
      log(colors.red, prefix, `Process exited with code ${code}`);
      if (onError) {
        onError(code);
      }
    }
  });

  return proc;
}

async function startApi(onError) {
  log(colors.cyan, 'API', '🚀 Starting API server...');

  // Load .env file from api-server directory
  const envPath = join(API_DIR, '.env');
  let apiEnv = {};

  if (checkFileExists(envPath)) {
    log(colors.cyan, 'API', `✅ Loading environment from ${envPath}`);
    apiEnv = loadEnvFile(envPath);
  } else {
    log(colors.yellow, 'API', '⚠️  No .env file found, using defaults');
  }

  // Merge with process environment
  const env = {
    ...process.env,
    ...apiEnv,
  };

  // Set default log level if not specified
  if (!env.RUST_LOG) {
    env.RUST_LOG = 'info,api_server=debug,sqlx=warn,tower_http=debug';
  }
  if (!env.LOG_JSON) {
    env.LOG_JSON = 'false';
  }

  log(colors.cyan, 'API', `🔧 RUST_LOG: ${env.RUST_LOG}`);
  log(colors.cyan, 'API', `🔧 LOG_JSON: ${env.LOG_JSON}`);
  log(colors.cyan, 'API', `🔧 SERVER_PORT: ${env.SERVER_PORT || '3000'}`);

  // Start API server
  const proc = spawnProcess('cargo', ['run'], { cwd: API_DIR, env }, 'API', colors.cyan, onError);

  // Wait for API to be ready
  log(colors.cyan, 'API', '⏳ Waiting for API server to be ready...');
  let attempts = 0;
  while (attempts < 30) {
    await new Promise((resolve) => setTimeout(resolve, 1000));
    if (await checkApiHealth()) {
      log(colors.green, 'API', '✅ API server is ready!');
      return proc;
    }
    attempts++;
  }

  log(colors.yellow, 'API', '⚠️  API server may not be ready yet, continuing...');
  return proc;
}

async function startWeb() {
  log(colors.magenta, 'WEB', '🚀 Starting Vite development server...');

  // Load .env.local file from project root
  const envPath = join(PROJECT_ROOT, '.env.local');
  let webEnv = {};

  if (checkFileExists(envPath)) {
    log(colors.magenta, 'WEB', `✅ Loading environment from ${envPath}`);
    webEnv = loadEnvFile(envPath);
  } else {
    log(colors.yellow, 'WEB', '⚠️  No .env.local file found');
  }

  const env = {
    ...process.env,
    ...webEnv,
  };

  // Set defaults if not specified
  if (!env.VITE_API_URL) {
    env.VITE_API_URL = 'http://localhost:3000/api';
  }
  if (!env.VITE_LOG_LEVEL) {
    env.VITE_LOG_LEVEL = 'INFO';
  }

  log(colors.magenta, 'WEB', `🔧 VITE_API_URL: ${env.VITE_API_URL}`);
  log(colors.magenta, 'WEB', `🔧 VITE_LOG_LEVEL: ${env.VITE_LOG_LEVEL}`);

  // Start Vite server
  const proc = spawnProcess(
    'pnpm',
    ['vite', 'dev'],
    { cwd: PROJECT_ROOT, env },
    'WEB',
    colors.magenta
  );

  return proc;
}

async function main() {
  const mode = process.argv[2] || 'full';

  console.log('');
  console.log('🚀 Crab Wholesale - Development Server');
  console.log('━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━');
  console.log('');

  const processes = [];

  // Error handler to kill all processes on failure
  const handleProcessError = (prefix, code) => {
    console.log('');
    log(colors.red, 'ERROR', `${prefix} failed with code ${code}, shutting down all processes...`);
    processes.forEach((proc) => {
      try {
        proc.kill();
      } catch (err) {
        // Ignore errors when killing processes
      }
    });
    process.exit(code);
  };

  if (mode === 'api' || mode === 'full') {
    const apiProcess = await startApi((code) => handleProcessError('API', code));
    processes.push(apiProcess);
  }

  if (mode === 'web' || mode === 'full') {
    // If in full mode, wait a bit for API to start
    if (mode === 'full') {
      await new Promise((resolve) => setTimeout(resolve, 2000));
    }
    const webProcess = await startWeb();
    processes.push(webProcess);
  }

  console.log('');
  console.log('━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━');
  console.log(`${colors.green}✅ Development server(s) started!${colors.reset}`);
  console.log('');
  console.log('📝 Press Ctrl+C to stop all servers');
  console.log('');

  // Handle Ctrl+C
  process.on('SIGINT', () => {
    console.log('');
    console.log(`${colors.yellow}⏹️  Stopping all servers...${colors.reset}`);
    processes.forEach((proc) => proc.kill());
    process.exit(0);
  });

  // Keep script alive
  await new Promise(() => {});
}

main().catch((error) => {
  console.error(`${colors.red}❌ Error:${colors.reset}`, error);
  process.exit(1);
});
