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
	/* Carte mere dans la penombre : fond indigo profond, PCB violet, dorure ENIG des contacts.
	   Contrastes AA verifies pour le texte sur le fond. L'or ne porte jamais de texte. */
	:global(:root) {
		--paper: #140b29;
		--paper-deep: #1f1340;
		--ink: #eeeaf8;
		--ink-soft: #b4a9d8;
		--accent: #b99dff;
		--board: #4b2a8c;
		--board-deep: #351d66;
		--board-side: #22114a;
		--chip-body: #0f0a1f;
		--chip-mark: #4a3f66;
		--chip-side: #07040f;
		--silk: #f7f5ff;
		--gold: #d4a72c;
		--gold-dim: #8a7440;
		--danger: #ff7a8f;
		--display: 'Martian Mono Variable', ui-monospace, monospace;
		--text: 'Atkinson Hyperlegible Next Variable', system-ui, sans-serif;
		color-scheme: dark;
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

	/* Boutons d'action : plein pour l'action principale, contour pour les autres */
	:global(:is(.primary, .secondary)) {
		padding: 0.5rem 1rem;
		border: 2px solid var(--accent);
		border-radius: 999px;
		font: inherit;
		font-weight: 700;
		cursor: pointer;
	}

	:global(.primary) {
		background: var(--accent);
		color: var(--paper);
	}

	:global(.secondary) {
		background: transparent;
		color: var(--accent);
	}

	:global(:is(.primary, .secondary):disabled) {
		opacity: 0.6;
		cursor: wait;
	}

	:global(:focus-visible) {
		outline: 3px solid var(--accent);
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
