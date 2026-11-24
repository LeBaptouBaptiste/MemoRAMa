import adapter from '@sveltejs/adapter-node';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vitest/config';

export default defineConfig({
	plugins: [
		sveltekit({
			compilerOptions: {
				// Force le mode runes, sauf pour les librairies. A retirer avec Svelte 6.
				runes: ({ filename }) =>
					filename.split(/[/\\]/).includes('node_modules') ? undefined : true
			},
			adapter: adapter()
		})
	],
	server: {
		// `npm run dev` hors conteneurs : /api vers `dotnet run` (port 5080)
		proxy: {
			'/api': process.env.API_URL ?? 'http://localhost:5080'
		}
	},
	test: {
		include: ['src/**/*.test.ts']
	}
});
