// Appels en meme origine : le reverse proxy envoie /api/* vers l'API
// (Caddy en compose et en prod, proxy de Vite avec `npm run dev`).

export type Hello = { message: string; visits: number };

export async function getJson<T>(path: string, fetchFn: typeof fetch = fetch): Promise<T> {
	const res = await fetchFn(`/api${path}`);
	if (!res.ok) throw new Error(`GET /api${path} -> HTTP ${res.status}`);
	return (await res.json()) as T;
}

export const getHello = (fetchFn?: typeof fetch) => getJson<Hello>('/hello', fetchFn);
