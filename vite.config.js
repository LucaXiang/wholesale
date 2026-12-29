import { defineConfig } from "vite";
import tailwindcss from "@tailwindcss/vite";
import adapter from "@sveltejs/adapter-static";
import { sveltekit } from "@sveltejs/kit/vite";

const host = process.env.TAURI_DEV_HOST;
export default defineConfig({
	plugins: [
		tailwindcss(),
		sveltekit({ adapter: adapter({ fallback: "index.html" }), prerender: { entries: [] } }),
	],
	clearScreen: false,
	server: {
		port: 1420,
		strictPort: true,
		host: host || false,
		hmr: host ? { protocol: "ws", host, port: 1421 } : undefined,
		watch: { ignored: ["**/src-tauri/**", "**/target/**", "**/api-server/**"] },
	},
});
