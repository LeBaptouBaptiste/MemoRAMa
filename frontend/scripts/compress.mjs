// Compresse en gzip (niveau max) les fichiers texte du build, a la place des originaux.
// Le binaire Rust embarque ces .gz et les sert tels quels (Content-Encoding: gzip).
import { readdir, readFile, rm, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { constants, gzipSync } from 'node:zlib';

const BUILD_DIR = 'build';
const TEXT_FILE = /\.(?:html|js|css|svg|json|txt|webmanifest)$/;

const files = await readdir(BUILD_DIR, { recursive: true, withFileTypes: true });
let before = 0;
let after = 0;
for (const entry of files) {
	if (!entry.isFile() || !TEXT_FILE.test(entry.name)) continue;
	const path = join(entry.parentPath, entry.name);
	const data = await readFile(path);
	const compressed = gzipSync(data, { level: constants.Z_BEST_COMPRESSION });
	await writeFile(`${path}.gz`, compressed);
	await rm(path);
	before += data.length;
	after += compressed.length;
}
process.stdout.write(`gzip : ${before} -> ${after} octets\n`);
