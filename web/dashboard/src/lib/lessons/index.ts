import type { Lesson, LessonId } from './types';
import { ai } from './ai';
import { domain } from './domain';
import { payment } from './payment';
import { sms } from './sms';
import { website } from './website';

/** Every lesson, in the order of the spec's table. */
export const LESSONS: Lesson[] = [website, domain, payment, sms, ai];

export function lessonById(id: string): Lesson | undefined {
	return LESSONS.find((l) => l.id === id);
}

export type { Lesson, LessonId, LessonMedia } from './types';

/**
 * Which lessons a dashboard screen links to. The notifications screen is about
 * Bale alerts, not SMS, so it links to none; the sms lesson is reached from the guide.
 */
export const SCREEN_LESSONS: Record<'site' | 'notify' | 'brain' | 'wallet', LessonId[]> = {
	site: ['website', 'domain'],
	notify: [],
	brain: ['ai'],
	wallet: ['payment']
};
