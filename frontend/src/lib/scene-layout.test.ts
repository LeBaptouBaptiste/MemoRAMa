import { describe, expect, it } from 'vitest';
import {
	addressAtX,
	bankOf,
	chipX,
	CHIP,
	easeInOutCubic,
	fitDistance,
	idlePose,
	pinX,
	PIN_PITCH,
	pointAlong,
	tracePoints,
	TRIP_MS,
	TRIP_TOTAL_MS,
	tripFrame,
	type Vec3
} from './scene-layout';

const close = (actual: Vec3, expected: Vec3) =>
	actual.forEach((value, i) => expect(value).toBeCloseTo(expected[i], 5));

describe('pins and chips', () => {
	it('lays the 256 pins left to right with a notch after the ROM', () => {
		expect(pinX(1) - pinX(0)).toBeCloseTo(PIN_PITCH);
		expect(pinX(0x40) - pinX(0x3f)).toBeGreaterThan(5 * PIN_PITCH);
		expect(pinX(0xff)).toBeCloseTo(-pinX(0));
	});

	it('finds the pin under a point, and nothing in the notch or outside', () => {
		for (const address of [0, 0x3f, 0x40, 0x9a, 0xff]) expect(addressAtX(pinX(address))).toBe(address);
		expect(addressAtX((pinX(0x3f) + pinX(0x40)) / 2)).toBeNull();
		expect(addressAtX(-20)).toBeNull();
		expect(addressAtX(20)).toBeNull();
	});

	it('centers the 8 chips on the board', () => {
		expect(chipX(0)).toBeCloseTo(-chipX(7));
		expect(chipX(4) - chipX(3)).toBeCloseTo(CHIP.pitch);
		expect(bankOf(0x41)).toBe(2);
	});
});

describe('trace', () => {
	it('runs from the start pin to the bus, along it, then into the target chip', () => {
		const [start, up, along, end] = tracePoints(0x00, 0xe7);
		expect(start[0]).toBeCloseTo(pinX(0x00));
		expect(up[0]).toBeCloseTo(start[0]);
		expect(along[2]).toBeCloseTo(up[2]);
		expect(end[0]).toBeCloseTo(along[0]);
		expect(end[2]).toBeCloseTo(CHIP.z + CHIP.depth / 2);
	});

	it('stays under the target chip even for a pin outside its footprint', () => {
		const end = tracePoints(0x00, 0x1f)[3];
		expect(end[0]).toBeLessThanOrEqual(chipX(0) + CHIP.width / 2);
	});

	it('finds points along the broken line by length', () => {
		const line: Vec3[] = [
			[0, 0, 0],
			[0, 0, 2],
			[2, 0, 2]
		];
		close(pointAlong(line, 0), [0, 0, 0]);
		close(pointAlong(line, 0.25), [0, 0, 1]);
		close(pointAlong(line, 0.75), [1, 0, 2]);
		close(pointAlong(line, 2), [2, 0, 2]);
		close(pointAlong([[1, 1, 1], [1, 1, 1]], 0.5), [1, 1, 1]);
	});
});

describe('camera', () => {
	it('eases in and out', () => {
		expect(easeInOutCubic(0)).toBe(0);
		expect(easeInOutCubic(0.5)).toBe(0.5);
		expect(easeInOutCubic(1)).toBe(1);
		expect(easeInOutCubic(0.25)).toBeLessThan(0.25);
	});

	it('steps back far enough to see a given width', () => {
		expect(fitDistance(2, 90, 1)).toBeCloseTo(1);
	});

	it('looks down on the board from the front', () => {
		const { position, target } = idlePose(10);
		expect(position[1]).toBeGreaterThan(0);
		expect(position[2]).toBeGreaterThan(target[2]);
	});
});

describe('tripFrame', () => {
	const points = tracePoints(0x01, 0xe7);
	const idle = idlePose(20);
	const at = (ms: number) => tripFrame(points, bankOf(0xe7), idle, ms);

	it('starts from the idle camera and dives toward the start pin', () => {
		expect(at(0)).toMatchObject({ phase: 'dive', head: 0, focus: 0, pose: idle });
		close(at(TRIP_MS.dive - 0.001).pose.target, points[0]);
	});

	it('follows the current along the trace', () => {
		const middle = at(TRIP_MS.dive + TRIP_MS.travel / 2);
		expect(middle).toMatchObject({ phase: 'travel', head: 0.5, focus: 1 });
		close(middle.pose.target, pointAlong(points, 0.5));
	});

	it('watches the chip light up, then steps back to idle', () => {
		const arrive = at(TRIP_MS.dive + TRIP_MS.travel + TRIP_MS.arrive / 2);
		expect(arrive).toMatchObject({ phase: 'arrive', head: 1, arrival: 0.5 });
		const back = at(TRIP_TOTAL_MS - TRIP_MS.back / 2);
		expect(back.phase).toBe('back');
		expect(back.focus).toBeCloseTo(0.5);
		expect(at(TRIP_TOTAL_MS)).toMatchObject({ phase: 'done', focus: 0, pose: idle });
	});
});
