import { sveltekit } from '@sveltejs/kit/vite';
import { svelteTesting } from '@testing-library/svelte/vite';
import { defineConfig } from 'vitest/config';
import { iconSprite } from './scripts/vite-icon-sprite.mjs';
import { localeTwins } from './scripts/vite-locale-twins.mjs';

export default defineConfig({
	plugins: [sveltekit(), svelteTesting(), iconSprite(), localeTwins(decodeURIComponent(new URL('.', import.meta.url).pathname))],
	server: { proxy: { '/v1': 'http://127.0.0.1:8080' } },
	test: {
		environment: 'jsdom',
		include: ['src/**/*.test.ts'],
		setupFiles: ['./src/vitest-setup.ts']
	}
});
