import { describe, expect, it } from 'vitest';
import { ERA_LABELS, ROOM_LABELS, ZONE_LABELS } from './labels';

describe('labels', () => {
	it('names every room, era and zone in French', () => {
		for (const labels of [ROOM_LABELS, ERA_LABELS, ZONE_LABELS]) {
			for (const label of Object.values(labels)) expect(label).not.toBe('');
		}
		expect(Object.keys(ROOM_LABELS)).toHaveLength(7);
		expect(ROOM_LABELS.energy).toBe('Énergie');
	});
});
