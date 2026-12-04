<script lang="ts">
	import { login, register, type Me } from '#lib/api.ts';
	import Dialog from '#lib/components/Dialog.svelte';

	type Props = { open: boolean; onclose: () => void; onsignedin: (me: Me) => void };

	let { open, onclose, onsignedin }: Props = $props();

	let username = $state('');
	let password = $state('');
	let problem = $state<string | null>(null);
	let busy = $state(false);

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		const creating = event.submitter instanceof HTMLButtonElement && event.submitter.value === 'register';
		busy = true;
		problem = null;
		try {
			const credentials = { username: username.trim(), password };
			const me = creating ? await register(credentials) : await login(credentials);
			password = '';
			onsignedin(me);
		} catch (error) {
			problem = error instanceof Error ? error.message : String(error);
		} finally {
			busy = false;
		}
	}
</script>

<Dialog {open} title="Votre compte visiteur" {onclose}>
	<form onsubmit={submit}>
		<label>
			Identifiant
			<input
				bind:value={username}
				autocomplete="username"
				required
				minlength="3"
				maxlength="24"
				pattern="[a-z0-9_\-]+"
				title="3 à 24 caractères parmi a-z, 0-9, _ et -"
			/>
		</label>
		<label>
			Mot de passe (10 caractères au moins)
			<input bind:value={password} type="password" autocomplete="current-password" required minlength="10" maxlength="128" />
		</label>
		{#if problem}<p class="problem" role="alert">{problem}</p>{/if}
		<div class="actions">
			<button type="submit" class="primary" value="login" disabled={busy}>Se connecter</button>
			<button type="submit" class="secondary" value="register" disabled={busy}>Créer un compte</button>
		</div>
	</form>
</Dialog>
