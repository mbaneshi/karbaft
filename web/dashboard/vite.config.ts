import { sveltekit } from '@sveltejs/kit/vite';
import { svelteTesting } from '@testing-library/svelte/vite';
import { defineConfig } from 'vitest/config';
import { iconSprite } from './scripts/vite-icon-sprite.mjs';
import { chunkList } from './scripts/vite-chunk-list.mjs';
import { ownWords } from './scripts/vite-own-words.mjs';

export default defineConfig({
	plugins: [sveltekit(), svelteTesting(), iconSprite(), chunkList(), ownWords()],
	server: { proxy: { '/v1': 'http://127.0.0.1:8080' } },
	test: {
		environment: 'jsdom',
		include: ['src/**/*.test.ts'],
		setupFiles: ['./src/vitest-setup.ts']
	}
});
