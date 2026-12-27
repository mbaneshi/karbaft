/**
 * Where the words of the languages live while the app runs (the build
 * rewrites `import … from './en/x'` into `__twin('en', 'lib/messages/en/x.ts')`, see
 * scripts/vite-locale-twins.mjs). A language's chunk is loaded once, before the first
 * screen. Persian is a chunk like the others, except for the few calls that read their module's
 * helpers: those keep their Persian in the code.
 */
type Words = Record<string, unknown>;
type Chunk = () => Promise<{ default: Record<string, Words> }>;

export function createRegistry(locale: string, chunks: Record<string, Chunk>) {
	/** Every file of every loaded chunk, by its key (the key says its language). */
	const table: Record<string, Words> = {};
	const have = new Set<string>();
	/** The chunks a reader of `lang` needs: its own, which also holds the English files it still falls back to. */
	const chainOf = (lang: string): string[] => (lang in chunks ? [lang] : []);
	const needed = chainOf(locale);
	return {
		chainOf,
		/**
		 * The words of one file. A language nobody asked for reads as nothing, so the other
		 * languages fall back as before (a reader of Portuguese gets an English file only where
		 * Portuguese is incomplete: the chunk holds just those). A language the reader NEEDS but
		 * that is not loaded yet is a bug (a message file ran before the loader finished): it
		 * throws here, once, instead of showing another language for the whole session. A file of
		 * the reader's own language that the chunk lacks is a bug too.
		 */
		twin(lang: string, key: string): Words {
			if (!have.has(lang)) {
				if (needed.includes(lang)) throw new Error(`twin ${lang} used before it was loaded: ${key}`);
				return table[key] ?? {};
			}
			if (!(key in table)) throw new Error(`missing twin ${lang} ${key}`);
			return table[key];
		},
		/**
		 * The Persian words of one call. Persian is the one language that is the code's own: a reader
		 * of another language needs none of it (resolve() takes the English or Portuguese words),
		 * so it reads as undefined; a reader of Persian who has no chunk yet is a bug and throws.
		 */
		fa(key: string): unknown {
			if (!have.has('fa')) {
				if (needed.includes('fa')) throw new Error(`Persian used before it was loaded: ${key}`);
				// A reader of another language gets Persian only where its chunk carries it: the files whose English is incomplete.
				return table[key];
			}
			if (!(key in table)) throw new Error(`missing Persian ${key}`);
			return table[key];
		},
		async load(chain: string[]): Promise<void> {
			await Promise.all(
				chain
					.filter((x) => !have.has(x))
					.map(async (x) => {
						Object.assign(table, (await chunks[x]()).default);
						have.add(x);
					})
			);
		}
	};
}
