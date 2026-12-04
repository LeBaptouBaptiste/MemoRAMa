// Geometrie de la barrette 3D et cinematique du signal, en unites du monde three.js (y vers le haut,
// la tranche des contacts face a la camera, vers +z). Calculs purs, sans WebGL.
import { CELL_COUNT, RAM_START } from './address.ts';

export type Vec3 = readonly [number, number, number];
export type Pose = { readonly position: Vec3; readonly target: Vec3 };

export const BOARD = { width: 26, depth: 7, thickness: 0.16 } as const;
export const BANK_SIZE = 32;
export const BANK_COUNT = CELL_COUNT / BANK_SIZE;
export const CHIP = { width: 2.6, depth: 3.2, height: 0.32, pitch: 3.1, z: -0.6 } as const;

const PIN_SPAN = 24.8;
const NOTCH_GAP = 0.6;
export const PIN_PITCH = (PIN_SPAN - NOTCH_GAP) / CELL_COUNT;
export const PIN_LENGTH = 0.8;
export const PIN_Z = BOARD.depth / 2 - PIN_LENGTH / 2 - 0.05;
const BUS_Z = 1.9;
const TRACE_Y = 0.03;
const CHIP_MARGIN = 0.3;

const IDLE_TARGET: Vec3 = [0, 0, 0.3];
const IDLE_ELEVATION_RAD = (52 * Math.PI) / 180;
const FOLLOW_OFFSET: Vec3 = [0, 1.9, 3.1];
const CHIP_VIEW_HEIGHT = 2.4;
const CHIP_VIEW_DISTANCE = 3.2;

/** Duree de chaque plan de la cinematique, en ms. */
export const TRIP_MS = { dive: 700, travel: 1400, arrive: 600, back: 800 } as const;
export const TRIP_TOTAL_MS = TRIP_MS.dive + TRIP_MS.travel + TRIP_MS.arrive + TRIP_MS.back;
/** Les infos de la case reapparaissent pendant le recul de la camera. */
export const TRIP_REVEAL_MS = TRIP_MS.dive + TRIP_MS.travel + TRIP_MS.arrive + 300;

export type TripPhase = 'dive' | 'travel' | 'arrive' | 'back' | 'done';
/**
 * Image de la cinematique a un instant : head = avancee du courant sur la piste (0 a 1),
 * arrival = avancee de l'eclat dans la puce, focus = 1 quand la camera a quitte sa place.
 */
export type TripFrame = {
	readonly phase: TripPhase;
	readonly head: number;
	readonly arrival: number;
	readonly focus: number;
	readonly pose: Pose;
};

const clamp01 = (n: number) => Math.min(1, Math.max(0, n));
const lerp = (a: number, b: number, t: number) => a + (b - a) * t;
const lerpVec = (a: Vec3, b: Vec3, t: number): Vec3 => [
	lerp(a[0], b[0], t),
	lerp(a[1], b[1], t),
	lerp(a[2], b[2], t)
];
const add = (a: Vec3, b: Vec3): Vec3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const distance = (a: Vec3, b: Vec3) => Math.hypot(b[0] - a[0], b[1] - a[1], b[2] - a[2]);

export function easeInOutCubic(t: number): number {
	const x = clamp01(t);
	return x < 0.5 ? 4 * x ** 3 : 1 - (-2 * x + 2) ** 3 / 2;
}

export function pinX(address: number): number {
	const notch = address >= RAM_START ? NOTCH_GAP : 0;
	return -PIN_SPAN / 2 + PIN_PITCH * (address + 0.5) + notch;
}

/** Case dont le contact se trouve en x ; null dans l'encoche ou hors du peigne. */
export function addressAtX(x: number): number | null {
	const local = x + PIN_SPAN / 2;
	const romEnd = PIN_PITCH * RAM_START;
	let index: number;
	if (local < romEnd) index = Math.floor(local / PIN_PITCH);
	else if (local < romEnd + NOTCH_GAP) return null;
	else index = Math.floor((local - NOTCH_GAP) / PIN_PITCH);
	return index >= 0 && index < CELL_COUNT ? index : null;
}

export function chipX(bank: number): number {
	return (bank - (BANK_COUNT - 1) / 2) * CHIP.pitch;
}

export const bankOf = (address: number) => Math.floor(address / BANK_SIZE);

/** Piste suivie par le courant : du contact de depart au bus, le long du bus, puis dans la puce. */
export function tracePoints(from: number, to: number): Vec3[] {
	const start: Vec3 = [pinX(from), TRACE_Y, PIN_Z - PIN_LENGTH / 2];
	const center = chipX(bankOf(to));
	const half = CHIP.width / 2 - CHIP_MARGIN;
	const endX = Math.min(Math.max(pinX(to), center - half), center + half);
	return [
		start,
		[start[0], TRACE_Y, BUS_Z],
		[endX, TRACE_Y, BUS_Z],
		[endX, TRACE_Y, CHIP.z + CHIP.depth / 2]
	];
}

/** Point situe a la fraction t de la longueur d'une ligne brisee. */
export function pointAlong(points: readonly Vec3[], t: number): Vec3 {
	const lengths = points.slice(1).map((point, i) => distance(points[i], point));
	let remaining = clamp01(t) * lengths.reduce((sum, length) => sum + length, 0);
	for (let i = 0; i < lengths.length; i++) {
		if (remaining <= lengths[i] && lengths[i] > 0) {
			return lerpVec(points[i], points[i + 1], remaining / lengths[i]);
		}
		remaining -= lengths[i];
	}
	return points[points.length - 1];
}

/** Recul de camera pour voir une largeur donnee a l'ecran. */
export function fitDistance(visibleWidth: number, fovDeg: number, aspect: number): number {
	return visibleWidth / (2 * Math.tan((fovDeg * Math.PI) / 360) * aspect);
}

export function idlePose(cameraDistance: number): Pose {
	const offset: Vec3 = [
		0,
		cameraDistance * Math.sin(IDLE_ELEVATION_RAD),
		cameraDistance * Math.cos(IDLE_ELEVATION_RAD)
	];
	return { position: add(IDLE_TARGET, offset), target: IDLE_TARGET };
}

const followPose = (point: Vec3): Pose => ({ position: add(point, FOLLOW_OFFSET), target: point });

const chipPose = (bank: number): Pose => {
	const x = chipX(bank);
	return {
		position: [x, CHIP_VIEW_HEIGHT, CHIP.z + CHIP.depth / 2 + CHIP_VIEW_DISTANCE],
		target: [x, 0, CHIP.z]
	};
};

const lerpPose = (a: Pose, b: Pose, t: number): Pose => ({
	position: lerpVec(a.position, b.position, t),
	target: lerpVec(a.target, b.target, t)
});

/** Plan de camera et etat du courant a un instant de la cinematique. */
export function tripFrame(
	points: readonly Vec3[],
	toBank: number,
	idle: Pose,
	elapsedMs: number
): TripFrame {
	const end = points[points.length - 1];
	let t = elapsedMs;
	if (t < TRIP_MS.dive) {
		const p = easeInOutCubic(t / TRIP_MS.dive);
		return { phase: 'dive', head: 0, arrival: 0, focus: p, pose: lerpPose(idle, followPose(points[0]), p) };
	}
	t -= TRIP_MS.dive;
	if (t < TRIP_MS.travel) {
		const head = easeInOutCubic(t / TRIP_MS.travel);
		return { phase: 'travel', head, arrival: 0, focus: 1, pose: followPose(pointAlong(points, head)) };
	}
	t -= TRIP_MS.travel;
	if (t < TRIP_MS.arrive) {
		const arrival = t / TRIP_MS.arrive;
		const pose = lerpPose(followPose(end), chipPose(toBank), easeInOutCubic(arrival));
		return { phase: 'arrive', head: 1, arrival, focus: 1, pose };
	}
	t -= TRIP_MS.arrive;
	if (t < TRIP_MS.back) {
		const p = easeInOutCubic(t / TRIP_MS.back);
		return { phase: 'back', head: 1, arrival: 1, focus: 1 - p, pose: lerpPose(chipPose(toBank), idle, p) };
	}
	return { phase: 'done', head: 1, arrival: 1, focus: 0, pose: idle };
}
