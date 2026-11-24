import { describe, expect, it, vi } from 'vitest';
import { getHello } from './api';

describe('getHello', () => {
	it('calls /api/hello and returns the payload', async () => {
		const fetchFn = vi.fn(async () => Response.json({ message: 'hi', visits: 3 }));
		await expect(getHello(fetchFn)).resolves.toEqual({ message: 'hi', visits: 3 });
		expect(fetchFn).toHaveBeenCalledWith('/api/hello');
	});

	it('throws on HTTP errors', async () => {
		const fetchFn = vi.fn(async () => new Response(null, { status: 502 }));
		await expect(getHello(fetchFn)).rejects.toThrow('HTTP 502');
	});
});
