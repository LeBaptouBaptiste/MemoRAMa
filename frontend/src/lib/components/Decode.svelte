<script lang="ts">
	import { decodeFrame } from '#lib/motion.ts';

	type Props = { text: string; delay?: number; duration?: number };

	let { text, delay = 0, duration = 450 }: Props = $props();

	let shown = $state('');

	$effect(() => {
		const target = text;
		if (matchMedia('(prefers-reduced-motion: reduce)').matches) {
			shown = target;
			return;
		}
		const start = performance.now() + delay;
		let frame = 0;
		const tick = (now: number) => {
			const progress = (now - start) / duration;
			shown = decodeFrame(target, progress);
			if (progress < 1) frame = requestAnimationFrame(tick);
		};
		frame = requestAnimationFrame(tick);
		return () => cancelAnimationFrame(frame);
	});
</script>

<!-- Le texte anime est masque aux lecteurs d'ecran, qui lisent directement le texte final -->
<span aria-hidden="true">{shown}</span><span class="sr-only">{text}</span>
