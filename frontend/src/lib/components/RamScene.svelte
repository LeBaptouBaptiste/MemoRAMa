<script lang="ts">
	import { onMount } from 'svelte';
	import { formatAddress } from '#lib/address.ts';
	import type { LabelFactory, RamScene } from '#lib/ram-scene.ts';

	type Props = {
		occupied: readonly number[];
		current: number;
		onselect: (address: number) => void;
		/** true pendant la cinematique, false quand la camera est revenue. */
		onfilming: (active: boolean) => void;
		/** WebGL indisponible : la page repasse sur la barrette CSS. */
		onunavailable: () => void;
		/**
		 * Change quand la page deplace la barrette sans la redimensionner (la console grandit) :
		 * le ResizeObserver ne voit pas un deplacement, la scene se recale ici.
		 */
		reflow: number;
	};

	let { occupied, current, onselect, onfilming, onunavailable, reflow }: Props = $props();

	const MAX_PIXEL_RATIO = 2;
	const BLOOM = { strength: 0.7, radius: 0.45, threshold: 0.82 } as const;

	let canvas = $state<HTMLCanvasElement>();
	let slot = $state<HTMLElement>();
	let ram = $state<RamScene>();
	let requestRender = () => {};
	let relayout = () => {};
	let previous: number | null = null;

	// Charge three.js a la demande : la page s'affiche sans attendre ce gros module
	async function start(): Promise<() => void> {
		const [THREE, { RamScene }, { EffectComposer }, { RenderPass }, { UnrealBloomPass }, { OutputPass }, { RoomEnvironment }] =
			await Promise.all([
				import('three'),
				import('#lib/ram-scene.ts'),
				import('three/examples/jsm/postprocessing/EffectComposer.js'),
				import('three/examples/jsm/postprocessing/RenderPass.js'),
				import('three/examples/jsm/postprocessing/UnrealBloomPass.js'),
				import('three/examples/jsm/postprocessing/OutputPass.js'),
				import('three/examples/jsm/environments/RoomEnvironment.js'),
				document.fonts.ready
			]);
		if (!canvas || !slot) throw new Error('RamScene: canvas absent');
		const target = slot;

		// Sobriete (GreenSkill F5, F6) : le composer rend la scene dans ses propres cibles, un tampon
		// multi-echantillonne sur le canvas ne lisserait que le quadrilatere final ; et une scene rendue a
		// la demande n'a pas besoin de reveiller le GPU dedie d'un portable
		const renderer = new THREE.WebGLRenderer({ canvas, antialias: false, powerPreference: 'low-power' });
		renderer.setPixelRatio(Math.min(devicePixelRatio, MAX_PIXEL_RATIO));
		renderer.toneMapping = THREE.ACESFilmicToneMapping;

		const makeLabel: LabelFactory = (text) => {
			const label = document.createElement('canvas');
			label.width = 256;
			label.height = 80;
			const context = label.getContext('2d');
			if (!context) throw new Error('RamScene: canvas 2D indisponible');
			context.fillStyle = '#ffffff';
			context.font = '600 44px "Martian Mono Variable", monospace';
			context.textAlign = 'center';
			context.textBaseline = 'middle';
			context.fillText(text, label.width / 2, label.height / 2);
			const texture = new THREE.CanvasTexture(label);
			texture.colorSpace = THREE.SRGBColorSpace;
			return texture;
		};

		const scene = new RamScene(makeLabel);
		const paper = getComputedStyle(document.documentElement).getPropertyValue('--paper').trim();
		scene.scene.background = new THREE.Color(paper);
		const pmrem = new THREE.PMREMGenerator(renderer);
		const environment = pmrem.fromScene(new RoomEnvironment(), 0.04).texture;
		scene.scene.environment = environment;

		const composer = new EffectComposer(renderer);
		composer.addPass(new RenderPass(scene.scene, scene.camera));
		composer.addPass(new UnrealBloomPass(new THREE.Vector2(1, 1), BLOOM.strength, BLOOM.radius, BLOOM.threshold));
		composer.addPass(new OutputPass());

		const layout = () => {
			const rect = target.getBoundingClientRect();
			renderer.setSize(innerWidth, innerHeight, false);
			composer.setSize(innerWidth, innerHeight);
			scene.frame(innerWidth, innerHeight, {
				centerX: rect.left + rect.width / 2,
				centerY: rect.top + rect.height / 2,
				width: rect.width
			});
			requestRender();
		};

		// Rendu a la demande : une image par changement, une boucle seulement pendant la cinematique
		let frameId = 0;
		const loop = (now: number) => {
			const filming = scene.update(now);
			composer.render();
			frameId = filming ? requestAnimationFrame(loop) : 0;
			if (!filming) onfilming(false);
		};
		requestRender = () => {
			if (!frameId) frameId = requestAnimationFrame(loop);
		};

		const observer = new ResizeObserver(layout);
		observer.observe(target);
		addEventListener('resize', layout);
		ram = scene;
		relayout = layout;
		layout();

		return () => {
			relayout = () => {};
			cancelAnimationFrame(frameId);
			observer.disconnect();
			removeEventListener('resize', layout);
			scene.dispose();
			environment.dispose();
			pmrem.dispose();
			composer.dispose();
			renderer.dispose();
		};
	}

	onMount(() => {
		let stop = () => {};
		let cancelled = false;
		start()
			.then((dispose) => {
				if (cancelled) dispose();
				else stop = dispose;
			})
			.catch(() => {
				if (!cancelled) onunavailable();
			});
		return () => {
			cancelled = true;
			stop();
		};
	});

	$effect(() => {
		const scene = ram;
		const to = current;
		if (!scene) return;
		scene.setCells(occupied, to);
		if (previous !== null && previous !== to) {
			scene.startTrip(previous, to, performance.now());
			onfilming(true);
		}
		previous = to;
		requestRender();
	});

	$effect(() => {
		void reflow;
		relayout();
	});

	const toScreen = (event: MouseEvent) => [
		(event.clientX / innerWidth) * 2 - 1,
		-(event.clientY / innerHeight) * 2 + 1
	] as const;

	function onClick(event: MouseEvent) {
		const address = ram?.pick(...toScreen(event));
		if (address !== undefined && address !== null) onselect(address);
	}

	function onPointerMove(event: PointerEvent) {
		if (!canvas || !ram) return;
		canvas.style.cursor = ram.pick(...toScreen(event)) === null ? '' : 'pointer';
	}
</script>

<!-- La barrette est dessinee en 3D derriere la page ; cette zone lui reserve sa place -->
<div
	class="slot"
	bind:this={slot}
	role="img"
	aria-label="Barrette mémoire en 3D, case {formatAddress(current)} sélectionnée"
></div>
<canvas class="scene" bind:this={canvas} onclick={onClick} onpointermove={onPointerMove} aria-hidden="true"></canvas>

<style>
	.slot {
		height: clamp(9rem, 26vh, 15rem);
		pointer-events: none;
	}

	.scene {
		/* Derriere les textes de la page, dans son contexte d'empilement */
		position: fixed;
		inset: 0;
		z-index: -1;
		width: 100vw;
		height: 100dvh;
	}
</style>
