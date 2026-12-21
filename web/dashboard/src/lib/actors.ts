import { ENTITIES } from '$lib/messages/entities';

/** What the history screens know about whoever made a change. */
export interface Acted {
	actor: string;
	actor_kind?: string | null;
	actor_name?: string | null;
}

/**
 * Who made a change, for display: the person's username, or a Persian label for the
 * system, the assistant and visitors; never the raw `sub`. A person who cannot be
 * named (gone, or not resolved) is «نامشخص». Servers before `actor_kind` only send
 * `actor`, read the same way.
 */
export function whoActed(r: Acted): { name?: string; label?: string } {
	const kind = r.actor_kind ?? (r.actor === 'system' ? 'system' : r.actor.startsWith('agent:') ? 'agent' : r.actor === 'visitor' ? 'visitor' : 'human');
	const name = r.actor_name ?? (r.actor_kind ? undefined : kind === 'human' ? r.actor : undefined);
	if (kind === 'human') return name ? { name } : { label: ENTITIES.actors.unknown };
	if (kind === 'agent') return name ? { label: ENTITIES.agentFor, name } : { label: ENTITIES.actors.agent };
	if (kind === 'system') return { label: ENTITIES.actors.system };
	if (kind === 'visitor') return { label: ENTITIES.actors.visitor };
	return { label: ENTITIES.actors.unknown };
}
