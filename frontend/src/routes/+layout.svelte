<script lang="ts">
	import '@fontsource-variable/martian-mono/standard.css';
	import '@fontsource-variable/atkinson-hyperlegible-next';
	import favicon from '#lib/assets/favicon.svg';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
</svelte:head>

{@render children()}

<style>
	/* PCB violet des cartes open hardware + dorure ENIG des contacts. Contrastes AA verifies
	   pour le texte : encre sur papier, serigraphie sur carte. L'or ne porte jamais de texte. */
	:global(:root) {
		--paper: #ece9f5;
		--paper-deep: #dcd7ec;
		--ink: #1e1438;
		--ink-soft: #4a3f66;
		--board: #4b2a8c;
		--board-deep: #351d66;
		--board-side: #22114a;
		--chip-side: #0d0820;
		--silk: #f7f5ff;
		--silk-dim: #a99fc6;
		--gold: #d4a72c;
		--gold-dim: #8a7440;
		--danger: #a3122a;
		--display: 'Martian Mono Variable', ui-monospace, monospace;
		--text: 'Atkinson Hyperlegible Next Variable', system-ui, sans-serif;
		color-scheme: light;
	}

	:global(body) {
		margin: 0;
		background: var(--paper);
		color: var(--ink);
		font-family: var(--text);
		font-size: 1.125rem;
		line-height: 1.55;
		-webkit-font-smoothing: antialiased;
	}

	:global(.sr-only) {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip-path: inset(50%);
		white-space: nowrap;
	}

	:global(:focus-visible) {
		outline: 3px solid var(--board);
		outline-offset: 3px;
	}

	@media (prefers-reduced-motion: reduce) {
		:global(*),
		:global(*::before),
		:global(*::after) {
			animation: none !important;
			transition: none !important;
		}
	}
</style>
