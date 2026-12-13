import type { Lesson } from './types';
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
