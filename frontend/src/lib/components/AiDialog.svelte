<script lang="ts">
	import { createMcpToken, type McpToken } from '#lib/api.ts';
	import Dialog from '#lib/components/Dialog.svelte';
	import { claudeMcpCommand, MCP_PATH } from '#lib/mcp-setup.ts';
	import { formatTtl } from '#lib/ram.ts';

	type Props = { open: boolean; onclose: () => void };

	let { open, onclose }: Props = $props();

	let issued = $state<McpToken | null>(null);
	let problem = $state<string | null>(null);
	let busy = $state(false);
	let copied = $state(false);

	const command = $derived(issued ? claudeMcpCommand(location.origin, issued.token) : '');

	async function issue() {
		busy = true;
		problem = null;
		copied = false;
		try {
			issued = await createMcpToken();
		} catch (error) {
			problem = error instanceof Error ? error.message : String(error);
		} finally {
			busy = false;
		}
	}

	async function copy() {
		try {
			await navigator.clipboard.writeText(command);
			copied = true;
		} catch {
			problem = 'Copie impossible : sélectionnez la commande et copiez-la à la main.';
		}
	}

	// Le jeton ne reste pas affiche : refermer la fenetre l'oublie
	function close() {
		issued = null;
		problem = null;
		onclose();
	}
</script>

<Dialog {open} title="Connecter mon IA" onclose={close}>
	<p class="intro">
		Votre IA peut chercher, ranger, modifier et libérer vos inventions à votre place, avec votre
		quota de cases. Créez un jeton et donnez-le-lui : il ouvre votre compte, ne le partagez pas.
	</p>
	{#if issued}
		<p>Commande pour Claude Code :</p>
		<pre class="command">{command}</pre>
		<p class="note">
			Autre assistant : serveur MCP <code>{location.origin}{MCP_PATH}</code>, en-tête
			<code>Authorization: Bearer</code> suivi du jeton. Il expire {formatTtl(issued.expiresInS)},
			ou plus tôt si le musée redémarre ; il ne s'affiche qu'une fois.
		</p>
		<div class="actions">
			<button type="button" class="primary" onclick={copy}>{copied ? 'Copiée' : 'Copier la commande'}</button>
		</div>
	{:else}
		<div class="actions">
			<button type="button" class="primary" onclick={issue} disabled={busy}>Créer un jeton</button>
		</div>
	{/if}
	{#if problem}<p class="problem" role="alert">{problem}</p>{/if}
</Dialog>

<style>
	.intro,
	.note {
		color: var(--ink-soft);
	}

	.command {
		margin: 0 0 1rem;
		padding: 0.75rem;
		border: 1px solid var(--chip-mark);
		border-radius: 0.4rem;
		background: var(--paper);
		color: var(--ink);
		font-family: var(--display);
		font-size: 0.8rem;
		white-space: pre-wrap;
		word-break: break-all;
		user-select: all;
	}

	code {
		color: var(--accent);
		font-family: var(--display);
		font-size: 0.85em;
		word-break: break-all;
	}

	.actions {
		display: flex;
		gap: 0.6rem;
	}
</style>
