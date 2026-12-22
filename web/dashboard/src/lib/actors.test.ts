import { describe, expect, it } from 'vitest';
import { whoActed } from './actors';
import { ENTITIES } from '$lib/messages/entities';

describe('whoActed', () => {
	it('names a person', () => {
		expect(whoActed({ actor: '0190-aaaa', actor_kind: 'human', actor_name: 'mehdi' })).toEqual({ name: 'mehdi' });
	});
	it('an unresolved person is unknown, never the raw id', () => {
		expect(whoActed({ actor: '0190-aaaa', actor_kind: 'human', actor_name: null })).toEqual({ label: ENTITIES.actors.unknown });
	});
	it('labels the system and visitors', () => {
		expect(whoActed({ actor: 'system', actor_kind: 'system' })).toEqual({ label: ENTITIES.actors.system });
		expect(whoActed({ actor: 'visitor', actor_kind: 'visitor' })).toEqual({ label: ENTITIES.actors.visitor });
	});
	it('an agent names its owner when known', () => {
		expect(whoActed({ actor: 'agent:0190', actor_kind: 'agent', actor_name: 'mehdi' })).toEqual({ label: ENTITIES.agentFor, name: 'mehdi' });
		expect(whoActed({ actor: 'agent:0190', actor_kind: 'agent', actor_name: null })).toEqual({ label: ENTITIES.actors.agent });
	});
	it('reads an old server that only sends the actor', () => {
		expect(whoActed({ actor: 'sara' })).toEqual({ name: 'sara' });
		expect(whoActed({ actor: 'system' })).toEqual({ label: ENTITIES.actors.system });
	});
});
