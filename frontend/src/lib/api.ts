// Appels en meme origine : le binaire sert le front et l'API
// (binaire Rust en prod, proxy de Vite avec `npm run dev`).

export type AppInfo = { readonly name: string; readonly version: string };

export async function getJson<T>(path: string, fetchFn: typeof fetch = fetch): Promise<T> {
	const res = await fetchFn(`/api${path}`);
	if (!res.ok) throw new Error(`GET /api${path} -> HTTP ${res.status}`);
	return (await res.json()) as T;
}

export const getInfo = (fetchFn?: typeof fetch) => getJson<AppInfo>('/info', fetchFn);
