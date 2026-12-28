/** English twin of routes/appointments/messages.ts (same shape). */
import { DEFAULT_PROVIDER } from '../../../routes/appointments/providerWord';

export const APPT = {
	title: 'Appointments',
	intro: 'One day\'s appointments, split by doctor. Change the status of each appointment with the buttons under it.',
	off: 'The appointments section is not switched on for this site.',
	settings: 'Appointment settings',
	allBookings: 'All appointments',
	allIntro: 'Appointments in time order.',
	ahead: 'Ahead',
	past: 'Past',
	search: 'Search all appointments',
	noneAhead: 'No appointments are booked for the coming days yet.',
	nonePast: 'No appointment has passed yet.',
	col: { day: 'Day', time: 'Time', name: 'Name', service: 'Service', provider: 'With', status: 'Status', code: 'Tracking code', updated: 'Last change' },
	next: 'Next appointments',
	waiting: (n: string) => `${n} waiting for confirmation`,
	more: (n: string) => `${n} more in the next 7 days`,
	goTo: (day: string) => `Go to ${day}`,
	newBooking: 'New appointment',
	today: 'Today',
	previousDay: 'Previous day',
	nextDay: 'Next day',
	dayPicker: 'Day',
	noBookings: 'No appointments booked',
	noProviders: 'No doctor has been defined yet.',
	phone: (m: string) => `Mobile ${m}`,
	tracking: (c: string) => `Tracking code ${c}`,
	reminder: { queued: 'waiting to be sent', failed: 'not sent', sent: 'sent', delivered: 'received', undelivered: 'not received', unknown: 'not known whether it was received' } as Record<string, string>,
	noReminder: { no_texts: 'not sent; this site sends no texts' } as Record<string, string>,
	reminderOf: (said: string) => `Reminder: ${said}`,
	approvalOf: (said: string) => `Approval text, in place of the reminder: ${said}`,
	statusFailed: 'The appointment status was not changed:',
	statusDone: 'The appointment status was changed.',
	retry: 'Try again',

	dialogTitle: 'New appointment',
	service: 'Service',
	provider: 'Doctor',
	anyProvider: 'Any doctor',
	time: 'Time',
	noServices: 'There is no active service for booking.',
	noSlots: 'There is no free time on this day.',
	pickService: 'Choose the service first.',
	pickProvider: 'Then choose the doctor.',
	words: (label?: string) => {
		// The server sends its default word in Persian when the owner set none.
		const own = label?.trim();
		const l = !own || own === DEFAULT_PROVIDER ? 'doctor' : own;
		const clinic = l === 'doctor';
		return {
			provider: l,
			any: clinic ? 'Any doctor' : 'Any',
			pick: `Then choose the ${l}.`,
			none: clinic ? 'No doctor has been defined yet.' : `No "${l}" has been defined yet.`,
			intro: `One day's appointments, split by ${l}. Change the status of each appointment with the buttons under it.`
		};
	},
	patientName: 'Patient name',
	mobile: 'Mobile',
	notify: 'Send the patient an appointment SMS',
	save: 'Book the appointment',
	cancel: 'Cancel',
	booked: (code: string) => `Appointment booked. Tracking code ${code}`,
	bookedPlain: 'Appointment booked.',

	move: 'Move',
	moveTitle: 'Move the appointment',
	moved: (code: string) => `Appointment moved. New tracking code ${code}`,
	movedPlain: 'Appointment moved.',
	noSms: 'SMS codes are on, but no SMS service is set up for this site, so patients cannot book online. Turn the SMS code off or set up SMS.'
};

/** English twin of the switches page copy. */
export const SWITCHES = {
	title: 'Appointment settings',
	intro: 'Every empty box has its own default. Each service and each doctor can also change some of them for itself.',
	back: 'Appointments',
	off: 'The appointments section is not switched on for this site.',
	engineDefault: 'Engine default',
	yours: 'Your setting',
	siteDefault: 'Site default',
	saved: 'Settings saved.',
	conflict: 'These settings were changed somewhere else at the same time. Reload the page.',
	on: 'On',
	off_: 'Off',
	sameAsDuration: 'Same as the service duration'
};

/** English twin of the working-hours card. */
export const CLOSED = {
	title: 'Closed days',
	intro: 'Close a day you are away so nobody books it. Open a day you work outside your usual hours here too.',
	from: 'Day',
	until: 'Until (for several days)',
	who: 'For',
	all: 'Everyone',
	branch: 'Branch',
	kind: 'This day',
	closed: 'Closed',
	open: 'Open',
	start: 'From (e.g. 10:00)',
	end: 'To',
	save: 'Save',
	saved: 'Saved.',
	remove: 'Remove',
	removeOf: (day: string) => `Remove ${day}`,
	removed: 'Removed.',
	list: 'Saved days',
	none: 'No day is saved.',
	past: 'That day has passed; choose today or a later day.',
	order: 'The last day is before the first.',
	pickDay: 'Choose a day.',
	times: 'For an open day, write the start and end times.',
	booked: (n: string) => `${n} appointments are booked on the first day. Closing it does not cancel them; tell those people yourself.`,
	range: (a: string, b: string) => `${a} to ${b}`
};

export const HOURS = {
	title: 'Bookable working hours',
	intro: 'A patient can book only on these days and times. If you close at noon, fill the second range too.',
	who: 'For whom',
	everyone: 'All doctors',
	uneven: 'The hours are not the same for every day or every doctor now; saving makes them alike.',
	days: 'Open days',
	weekdays: ['Saturday', 'Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday'],
	first: 'First range',
	second: 'Second range (optional)',
	from: 'From',
	to: 'To',
	save: 'Save working hours',
	confirm: 'Yes, save',
	saved: 'Working hours saved.',
	invalid: 'Check the times: each range ends after it starts, minutes are multiples of 5, and the two ranges do not overlap.',
	others: (name: string) => `The other doctors have different hours; only ${name}'s change here.`,
	closes: (days: string, name: string) => `${days} closes for ${name}`,
	opens: (days: string, name: string) => `${days} opens for ${name}`,
	moves: (name: string, days: string, from: string, to: string) => `${name}, ${days}: ${from} becomes ${to}`,
	between: (start: string, end: string) => `${start} to ${end}`,
	and: ' and ',
	outside: (n: string) => `${n} booked appointment(s) fall outside these hours. They are not cancelled and stay as they are.`,
	noDoctors: 'Add a doctor first.',
	closed: (days: string) => `${days}: marked closed, so no time would be offered. If you work then, first remove it from the closed days and save; if it is closed for one doctor only, on that doctor.`,
	inactive: (n: string) => `${n} switched-off doctor(s) keep their earlier hours and are not changed here; set their hours too if you switch them back on.`,
	toClosedDays: 'Closed days (below on this page)',
	toDoctors: 'Doctors',
	openings: (n: string) => `${n} dated rule(s) or one-off opening(s) stay in force and may open times outside these hours.`,
	toOverrides: 'Closed days',
	toRules: 'Dated working hours',
	pageText: 'The working-hours text on the site pages is separate; write it the same way.',
	toPages: 'Pages'
};
