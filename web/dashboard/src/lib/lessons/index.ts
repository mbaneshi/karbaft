import type { Lesson, LessonId } from './types';
import { ai } from './ai';
import { bands } from './bands';
import { blocks } from './blocks';
import { domain } from './domain';
import { history } from './history';
import { closeDay, hours, photo, price } from './howto';
import { ladder } from './ladder';
import { moduleBlocks } from './moduleBlocks';
import { payment } from './payment';
import { rent } from './rent';
import { sms } from './sms';
import { website } from './website';

/** The changes an owner makes most; first in the guide. */
export const HOWTO: Lesson[] = [price, hours, photo, closeDay];

/** Every lesson: the how-to ones, then in the order of the spec's table. */
export const LESSONS: Lesson[] = [...HOWTO, website, domain, payment, sms, ai, ladder, bands, blocks, history, moduleBlocks, rent];

export function lessonById(id: string): Lesson | undefined {
	return LESSONS.find((l) => l.id === id);
}

export type { Lesson, LessonId, LessonMedia } from './types';

/**
 * Which lessons a dashboard screen links to. The notifications screen links to
 * the sms lesson (owner alerts can go out by SMS once a mobile number is set).
 */
export const SCREEN_LESSONS: Record<'site' | 'notify' | 'brain' | 'wallet', LessonId[]> = {
	site: ['website', 'domain'],
	notify: ['sms'],
	brain: ['ai'],
	wallet: ['payment']
};
