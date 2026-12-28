import { BAZDID } from '$lib/messages/bazdid';
import { worded, type ScreenDocument } from '.';
import file from './bazdid-overview.json';

/** The visit reports' overview, worded in the language of this page load. */
export const BAZDID_OVERVIEW = worded(file, BAZDID) as unknown as ScreenDocument;
