import type { ModuleTexts } from '$lib/moduleTexts';

/** The English twin of ../texts.ts (same shape). */
export const TEXTS: ModuleTexts = {
	guides: {
		'/e/location': { why: 'The places where you give appointments.', example: 'The Mollasadra office.', steps: ['Record the place', 'Add the services', 'Set the opening hours'] },
		'/e/service': { why: 'What a customer books an appointment for.', example: '"Check-up", 30 minutes.', steps: ['Make the service', 'Set the duration', 'Link it to a provider'] },
		'/e/provider': { why: 'The person who performs the service.', example: 'A sample person.', steps: ['Record the name', 'Link their services', 'Set their hours'] },
		'/e/provider_service': { why: 'Who gives which service.', example: 'Sample person: one service.', steps: ['Choose the provider', 'Choose the service', 'Save'] },
		'/e/resource_pool': { why: 'Shared things that need an appointment.', example: 'A room or a dental unit.', steps: ['Make the group', 'Add the units', 'Link it to a service'] },
		'/e/resource_unit': { why: 'Each unit of a resource group.', example: 'Dental unit number 2.', steps: ['Choose the group', 'Write the unit name', 'Save'] },
		'/e/service_requirement': { why: 'The resource a service needs.', example: 'An implant needs one dental unit.', steps: ['Choose the service', 'Choose the resource', 'Save'] },
		'/e/availability_rule': { why: 'Repeating working hours.', example: 'Saturdays 9 to 13.', steps: ['Choose the day', 'Give the start and end time', 'Save'] },
		'/e/availability_override': { why: 'An exception for one particular day.', example: 'Thursday is closed.', steps: ['Choose the date', 'Choose open or closed', 'Save'] },
		'/e/booking': { why: 'All the appointments that have been booked.', example: 'The 10 o\'clock appointment on Saturday.', steps: ['Find the appointment', 'See the details', 'Update the status'] },
		'/e/booking_settings': { why: 'The rules for taking appointments.', example: 'How many days ahead appointments are given.', steps: ['Open the setting', 'Change the number', 'Save'] },
		'/appointments': { why: 'Today\'s appointments and the days after.', example: 'You can see that 11 o\'clock is free.', steps: ['Choose the day', 'Open the appointment', 'Mark present or absent'] },
		'/appointments/closed': { why: 'Close a day you are away.', example: 'Tomorrow is closed.', steps: ['Choose the day', 'Pick closed or open', 'Save'] },
		'/appointments/settings': { why: 'The SMS messages and booking rules.', example: 'A reminder one day before.', steps: ['Change the option', 'Look at the text', 'Save'] },
	},
	about: 'Online booking, working days, doctors or specialists, and services.',
	needs: 'Before visitors can book, you need to enter a branch, a service, a doctor or specialist and the working hours.',
	feature: 'Appointments'
};
