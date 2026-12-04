// Calculs purs des animations de la barrette CSS (repli sans WebGL) : signal, inclinaison, texte decode.
import { random as defaultRandom } from './random.ts';

/** Duree du trajet du signal d'une case a l'autre ; le decodage du texte demarre a l'arrivee. */
export const SIGNAL_MS = 900;

const GLYPHS = '0123456789ABCDEF';

export type Point = { readonly x: number; readonly y: number };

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
	random: () => number = defaultRandom
): string {
	const chars = [...text];
	const revealed = Math.floor(chars.length * Math.min(1, Math.max(0, progress)));
	return chars
		.map((char, index) =>
			index < revealed || char === ' ' ? char : GLYPHS[Math.floor(random() * GLYPHS.length)]
		)
		.join('');
}
