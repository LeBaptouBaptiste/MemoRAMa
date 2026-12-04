// Adresses de la barrette : 256 cases, ROM sous RAM_START, RAM au-dessus.
export const CELL_COUNT = 256;
export const RAM_START = 0x40;

const HEX_ADDRESS = /^(?:0x)?([0-9a-f]{1,2})$/i;

export function parseAddress(raw: string): number | null {
	const match = HEX_ADDRESS.exec(raw.trim());
	return match ? Number.parseInt(match[1], 16) : null;
}

export function formatAddress(address: number): string {
	return `0x${address.toString(16).toUpperCase().padStart(2, '0')}`;
}

export function isRom(address: number): boolean {
	return address < RAM_START;
}

/**
 * Case occupee suivante (delta = 1) ou precedente (delta = -1), en bouclant.
 * Depuis une case vide, on part de sa position dans la barrette.
 */
export function stepOccupied(current: number, occupied: readonly number[], delta: 1 | -1): number | null {
	if (occupied.length === 0) return null;
	const sorted = [...occupied].sort((a, b) => a - b);
	if (delta === 1) return sorted.find((a) => a > current) ?? sorted[0];
	return sorted.findLast((a) => a < current) ?? sorted[sorted.length - 1];
}
