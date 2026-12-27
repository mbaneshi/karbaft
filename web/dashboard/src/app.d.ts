declare global {
	namespace App {}
}

/** Provided by scripts/vite-locale-twins.mjs: the words of each language, loaded per language. */
declare module 'virtual:karb-twins' {
	export function twinChain(locale: string): string[];
	export function loadTwins(chain: string[]): Promise<void>;
	export function __twin(lang: string, key: string): Record<string, unknown>;
}
export {};
