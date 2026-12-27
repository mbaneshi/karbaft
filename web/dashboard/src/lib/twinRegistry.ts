/**
 * Where the words of the languages other than Persian live while the app runs (the build
 * rewrites `import … from './en/x'` into `__twin('en', 'lib/messages/en/x.ts')`, see
 * scripts/vite-locale-twins.mjs). A language's chunk is loaded once, before the first
 * screen. Persian is in the code.
 */
type Words = Record<string, unknown>;
type Chunk = () => Promise<{ default: Record<string, Words> }>;

export function createRegistry(locale: string, chunks: Record<string, Chunk>) {
	const loaded: Record<string, Record<string, Words>> = {};
	/** The chunks a reader of `lang` needs: English is a language like any other. */
	const chainOf = (lang: string): string[] => (lang !== 'fa' && lang in chunks ? [lang] : []);
	const needed = chainOf(locale);
	return {
		chainOf,
		/**
		 * The words of one file. A language nobody asked for reads as nothing, so the
		 * other languages fall back as before. A language the reader NEEDS but that is not
		 * loaded yet is a bug (a message file ran before the loader finished): it throws
		 * here, once, instead of showing another language for the whole session.
		 */
		twin(lang: string, key: string): Words {
			const l = loaded[lang];
			if (!l) {
				if (needed.includes(lang)) throw new Error(`twin ${lang} used before it was loaded: ${key}`);
				return {};
			}
			if (!(key in l)) throw new Error(`missing twin ${lang} ${key}`);
			return l[key];
		},
		async load(chain: string[]): Promise<void> {
			await Promise.all(
				chain
					.filter((x) => !loaded[x])
					.map(async (x) => {
						loaded[x] = (await chunks[x]()).default;
					})
			);
		}
	};
}
