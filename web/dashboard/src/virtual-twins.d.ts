/** Provided by scripts/vite-locale-twins.mjs: the words of each language, loaded per language. */
declare module 'virtual:karb-twins' {
	export function twinChain(): string[];
	export function loadTwins(chain: string[]): Promise<void>;
	export function __fa(key: string): unknown;
	export function __twin(lang: string, key: string): Record<string, unknown>;
}
