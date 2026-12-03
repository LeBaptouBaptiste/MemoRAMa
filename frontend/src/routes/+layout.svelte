<script lang="ts">
	import favicon from '#lib/assets/favicon.svg';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
</svelte:head>

{@render children()}

<style>
	/* Palette « circuit imprime » : contrastes AA sur fond sombre */
	:global(:root) {
		--pcb: #0c1a14;
		--pcb-dark: #07110c;
		--trace: #1f4a35;
		--slot-rom: #1b3328;
		--slot-ram: #142a20;
		--chip-light: #1d2421;
		--chip-dark: #111614;
		--gold: #e6c065;
		--copper: #d08a4f;
		--signal: #5ef2a4;
		--text: #eef5f0;
		--muted: #a9c2b4;
		--danger: #ff8a80;
		--mono: ui-monospace, 'Cascadia Code', 'JetBrains Mono', Menlo, Consolas, monospace;
		color-scheme: dark;
	}

	:global(body) {
		margin: 0;
		background: var(--pcb);
		color: var(--text);
		font-family: system-ui, -apple-system, 'Segoe UI', Roboto, sans-serif;
	}

	@media (prefers-reduced-motion: reduce) {
		:global(*) {
			animation: none !important;
			transition: none !important;
		}
	}
</style>
