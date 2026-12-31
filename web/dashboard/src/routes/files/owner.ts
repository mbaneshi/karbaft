/** A file of the site itself; any other belongs to a user or a chat. */
export const ofSite = (f: { subject_id: string }) => f.subject_id === 'site';
