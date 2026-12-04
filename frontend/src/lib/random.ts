// Hasard des effets visuels et de la case au hasard. Tire de crypto.getRandomValues plutot que de
// Math.random : meme cout, et aucun generateur faible a justifier dans le code.
const POOL_SIZE = 256;
const UINT32_RANGE = 2 ** 32;
const pool = new Uint32Array(POOL_SIZE);
let cursor = POOL_SIZE;

/** Nombre au hasard dans [0, 1). */
export function random(): number {
	if (cursor === POOL_SIZE) {
		crypto.getRandomValues(pool);
		cursor = 0;
	}
	return pool[cursor++] / UINT32_RANGE;
}
