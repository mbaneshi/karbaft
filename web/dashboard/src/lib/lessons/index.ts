import type { Lesson } from './types';
import { website } from './website';

/** Every lesson, in the order of the spec's table. */
export const LESSONS: Lesson[] = [website];

export function lessonById(id: string): Lesson | undefined {
	return LESSONS.find((l) => l.id === id);
}

export type { Lesson, LessonId, LessonMedia } from './types';
