import { describe, expect, it } from 'vitest';
import engine from './fixtures/engine-defaults.json';
import { ENGINE_DEFAULTS } from './switchHints';

describe('ENGINE_DEFAULTS', () => {
	// The fixture is `switches::resolve` with nothing set, written by the
	// Rust test `dashboard_engine_defaults_fixture_is_current`.
	it('matches the engine', () => {
		expect(ENGINE_DEFAULTS).toEqual(engine);
	});
});
