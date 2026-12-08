import { fieldMessage, problemMessage } from '$lib/messages';
import { Problem } from '$lib/api/core';
import { PATTERNS } from '$lib/messages/patterns';

const p = (code: string) => problemMessage(new Problem({ status: 400, title: '', detail: '', code }));

/** The error codes the form can show, with the Persian message the person sees (catalog contract). */
export const PATTERN_ERRORS: { code: string; message: string }[] = [
	{ code: 'validation.failed', message: PATTERNS.fixErrors },
	{ code: 'validation.failed /data/<field>: required', message: fieldMessage('required') },
	{ code: 'validation.failed /data/<field>: minimum', message: fieldMessage('minimum') },
	{ code: 'validation.failed /data/<field>: enum', message: fieldMessage('enum') },
	{ code: 'entity.conflict', message: p('entity.conflict') },
	{ code: 'entity.not_found', message: p('entity.not_found') },
	{ code: 'auth.forbidden', message: p('auth.forbidden') },
	{ code: 'command.needs_approval', message: p('command.needs_approval') }
];
