import adapter from '@sveltejs/adapter-static';
import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';

/** @type {import('@sveltejs/kit').Config} */
const config = {
  // Consult https://svelte.dev/docs#compile-time-svelte-preprocess
  // for more information about preprocessors
  preprocess: vitePreprocess(),

  kit: {
    adapter: adapter({
      // Tauri 需要静态构建
      pages: 'build',
      assets: 'build',
      fallback: 'index.html', // SPA模式
      precompress: false,
      strict: true
    }),
    alias: {
      $lib: './src/lib',
      '@/*': './src/*'
    },
    // 禁用 SSR，因为这是 Tauri 应用
    prerender: {
      entries: []
    }
  }
};

export default config;
