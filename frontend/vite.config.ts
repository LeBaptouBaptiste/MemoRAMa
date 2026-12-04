import adapter from '@sveltejs/adapter-static';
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
			// SPA statique embarquee dans le binaire Rust ; index.html sert toutes les routes
			adapter: adapter({ fallback: 'index.html' }),
			// Politique posee en <meta> dans index.html, avec le hash du script de demarrage.
			// Styles inline permis : la page et les directives style: de Svelte en posent, et un
			// style injecte ne peut pas executer de code. frame-ancestors est pose par le serveur
			// (ignore dans une balise meta).
			csp: {
				mode: 'hash',
				directives: {
					'default-src': ['self'],
					'script-src': ['self'],
					'style-src': ['self', 'unsafe-inline'],
					'img-src': ['self', 'data:'],
					'connect-src': ['self'],
					'object-src': ['none'],
					'base-uri': ['none'],
					'form-action': ['self']
				}
			}
		})
	],
	server: {
		// `npm run dev` : /api, /health et le mode texte vers `cargo run` (port 8080)
		proxy: {
			'/api': process.env.API_URL ?? 'http://localhost:8080',
			'/health': process.env.API_URL ?? 'http://localhost:8080'
		}
	},
	test: {
		include: ['src/**/*.test.ts'],
		coverage: {
			provider: 'v8',
			reporter: ['text', 'lcov'],
			include: ['src/lib/**/*.ts'],
			exclude: ['src/**/*.test.ts']
		}
	}
});
