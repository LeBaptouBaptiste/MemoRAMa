// Calculs purs des animations : cinematique de camera, trajet du signal, inclinaison, texte decode.

/** Cinematique d'un changement de case : zoom sur la barrette, signal, pause, dezoom, infos. */
export const ZOOM_MS = 500;
export const SIGNAL_MS = 900;
export const HOLD_MS = 250;
/** Moment ou la camera repart en arriere. */
export const ZOOM_OUT_AT_MS = ZOOM_MS + SIGNAL_MS + HOLD_MS;
/** Moment ou les infos de la case reapparaissent, camera revenue. */
export const INFO_AT_MS = ZOOM_OUT_AT_MS + ZOOM_MS;

const GLYPHS = '0123456789ABCDEF';
const SHOT_MARGIN_PX = 160;
const SHOT_FILL = 0.8;
const MIN_ZOOM = 1.2;
const MAX_ZOOM = 2.6;

export type Point = { readonly x: number; readonly y: number };
export type Rect = {
	readonly left: number;
	readonly top: number;
	readonly width: number;
	readonly height: number;
};
/** Plan de camera : point fixe du zoom, decalage pour le ramener au centre, facteur de zoom. */
export type Shot = { readonly origin: Point; readonly shift: Point; readonly scale: number };

/** Cadre la portion de barrette entre deux contacts, au centre de l'ecran, aussi grande que possible. */
export function cameraShot(from: Rect, to: Rect, module: Rect, frame: Rect): Shot {
	const r = (n: number) => Math.round(n * 10) / 10;
	const left = Math.min(from.left, to.left);
	const right = Math.max(from.left + from.width, to.left + to.width);
	const span = right - left + SHOT_MARGIN_PX;
	const fit = Math.min((frame.width * SHOT_FILL) / span, (frame.height * SHOT_FILL) / module.height);
	const origin = { x: r((left + right) / 2 - frame.left), y: r(module.top + module.height / 2 - frame.top) };
	return {
		origin,
		shift: { x: r(frame.width / 2 - origin.x), y: r(frame.height / 2 - origin.y) },
		scale: r(Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, fit)))
	};
}

/** Trace en angles droits, facon piste de circuit imprime : monte au bus, le longe, puis monte a l'arrivee. */
export function signalPath(from: Point, to: Point, busY: number): string {
	const r = (n: number) => Math.round(n * 10) / 10;
	return `M ${r(from.x)} ${r(from.y)} V ${r(busY)} H ${r(to.x)} V ${r(to.y)}`;
}

/** Inclinaison (en degres) qui suit le pointeur : centre de l'ecran = a plat. */
export function tilt(
	pointerX: number,
	pointerY: number,
	width: number,
	height: number,
	maxDeg: number
): Point {
	const clamp = (n: number) => Math.min(1, Math.max(-1, n));
	const nx = clamp((pointerX / width) * 2 - 1);
	const ny = clamp((pointerY / height) * 2 - 1);
	const r = (n: number) => Math.round(n * 100) / 100 + 0;
	return { x: r(-ny * maxDeg), y: r(nx * maxDeg) };
}

/** Image du texte en cours de decodage : le debut est fige, le reste est du bruit hexa. */
export function decodeFrame(
	text: string,
	progress: number,
	random: () => number = Math.random
): string {
	const chars = [...text];
	const revealed = Math.floor(chars.length * Math.min(1, Math.max(0, progress)));
	return chars
		.map((char, index) =>
			index < revealed || char === ' ' ? char : GLYPHS[Math.floor(random() * GLYPHS.length)]
		)
		.join('');
}
