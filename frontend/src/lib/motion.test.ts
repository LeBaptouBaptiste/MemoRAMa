import { describe, expect, it } from 'vitest';
import { decodeFrame, signalPath, tilt } from './motion';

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
