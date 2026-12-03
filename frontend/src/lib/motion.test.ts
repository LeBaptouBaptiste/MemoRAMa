import { describe, expect, it } from 'vitest';
import { cameraShot, decodeFrame, signalPath, tilt } from './motion';

describe('signalPath', () => {
	it('draws a right-angled trace through the bus', () => {
		expect(signalPath({ x: 10, y: 200 }, { x: 300.26, y: 80 }, 150)).toBe(
			'M 10 200 V 150 H 300.3 V 80'
		);
	});
});

describe('tilt', () => {
	it('is flat at the center of the screen', () => {
		expect(tilt(500, 400, 1000, 800, 6)).toEqual({ x: 0, y: 0 });
	});

	it('leans toward the pointer and clamps outside the screen', () => {
		expect(tilt(1000, 0, 1000, 800, 6)).toEqual({ x: 6, y: 6 });
		expect(tilt(-500, 2000, 1000, 800, 6)).toEqual({ x: -6, y: -6 });
	});
});

describe('decodeFrame', () => {
	it('is pure noise at the start, keeping spaces', () => {
		expect(decodeFrame('ab cd', 0, () => 0)).toBe('00 00');
	});

	it('reveals the text from the left as it progresses', () => {
		expect(decodeFrame('abcd', 0.5, () => 0.99)).toBe('abFF');
		expect(decodeFrame('abcd', 1)).toBe('abcd');
		expect(decodeFrame('abcd', 2)).toBe('abcd');
	});
});

describe('cameraShot', () => {
	const frame = { left: 0, top: 0, width: 1000, height: 800 };
	const module = { left: 100, top: 500, width: 800, height: 200 };
	const pin = (left: number) => ({ left, top: 680, width: 4, height: 20 });

	it('zooms close on two neighbouring pins and brings them to the center', () => {
		expect(cameraShot(pin(300), pin(310), module, frame)).toEqual({
			origin: { x: 307, y: 600 },
			shift: { x: 193, y: -200 },
			scale: 2.6
		});
	});

	it('zooms less when the signal crosses the whole module', () => {
		expect(cameraShot(pin(900), pin(100), module, frame).scale).toBe(1.2);
	});

	it('keeps the module height in view', () => {
		const tall = { ...module, height: 400 };
		expect(cameraShot(pin(400), pin(500), tall, frame).scale).toBe(1.6);
	});

	it('works in coordinates relative to the frame', () => {
		const shifted = { ...frame, left: 50, top: 20 };
		expect(cameraShot(pin(300), pin(310), module, shifted).origin).toEqual({ x: 257, y: 580 });
	});
});
