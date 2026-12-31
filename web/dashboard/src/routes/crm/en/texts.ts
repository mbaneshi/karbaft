import type { ModuleTexts } from '$lib/moduleTexts';

/** The English twin of ../texts.ts (same shape). */
export const TEXTS: ModuleTexts = {
	guides: {
		'/e/crm_business': { why: 'The companies and practices you work with; every customer or lead is a business.', example: 'A partner pharmacy.', related: 'Each business has its own contacts and sales opportunities, and each opportunity its own activities.', steps: ['Record the business', 'Add its contact', 'Create a sales opportunity'] },
		'/e/crm_contact': { why: 'The people of each business: name, role and how to reach them.', example: 'A company\'s purchasing manager.', related: 'Each contact belongs to a business; record the business first.', steps: ['Record the name and contact details', 'Link them to a business', 'Write down the activities'] },
		'/e/crm_opportunity': { why: 'Each possible deal with a business, and the stage it is at.', example: 'A website price offer for a law office.', related: 'Each opportunity belongs to a business; the pipeline shows the same opportunities as stage columns.', steps: ['Create the opportunity', 'Set the stage', 'Record the follow-up'] },
		'/e/crm_activity': { why: 'Calls, meetings and follow-ups of each sales opportunity, done or still to do.', example: '"Call on Saturday".', related: 'Each activity belongs to a sales opportunity, and each opportunity to a business.', steps: ['Write the activity', 'Set a date', 'Save'] },
		'/crm': { why: 'The same sales opportunities as stage columns; move the cards.', example: 'Three offers are waiting for a reply.', related: 'Each card is a sales opportunity; a stage changed here changes in the list of opportunities too.', steps: ['Look at the columns', 'Move the opportunity', 'Set a follow-up'] },
		'/sales': { why: 'Every sales opportunity at a glance, with city, phone, stage and next follow-up.', example: 'Two clinics need a follow-up today.', related: 'These are the same opportunities as the pipeline; to change a stage, open the opportunity or go to the pipeline.', steps: ['Look at the overdue ones', 'Narrow by stage or city', 'Open the opportunity'] },
	},
	about: 'Full customer management: businesses, contacts, sales opportunities and the pipeline.',
	feature: 'Customers',
	inboxSources: { crm_outreach_draft: 'Message ready to send', crm_unreadable_no: 'Unreadable record' }
};
