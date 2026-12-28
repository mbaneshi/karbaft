import { ltr } from '../../lessons/types';

/** English twins of the owner lessons in `$lib/lessons/*.ts` (same shape as each Lesson). */

export const website = {
	id: 'website',
	title: 'How does a website work?',
	short: 'Website',
	answer: 'Your website is a few pages kept on a computer that is always on, and anyone who types its address sees those pages.',
	comparison: 'Like a shop: the computer is the shop, the pages are the window displays and the site address is the sign over the door.',
	steps: [
		'You write the pages in this dashboard and save them.',
		'The computer the site runs on keeps the pages and stays on all the time.',
		'A visitor types the site address in their browser.',
		'The computer sends them those pages and they see them.'
	],
	yours: ['Writing and changing the text and photos of the pages', 'Telling us the business name and address in the site settings'],
	ours: ['Keeping the computer the site runs on switched on', 'Backing up your pages', 'Sending the pages to anyone who types the address'],
	words: [
		{ term: 'Page', meaning: 'A piece of writing with its photos, which the visitor sees on their own screen.' },
		{ term: 'Site address', meaning: 'What people type at the top of the browser to reach your site.' },
		{ term: 'Browser', meaning: 'The program a visitor uses to open the site.' }
	],
	screen: { href: '/settings/site', label: 'Site settings' }
};

export const domain = {
	id: 'domain',
	title: 'What is a domain and how is it bought?',
	short: 'Domain',
	answer: 'A domain is your site\'s address, which people type in the browser; it is rented yearly and connected to your site.',
	comparison: 'Like the sign and address of a shop: people find you by it, and you must renew it every year.',
	steps: [
		'You find a short, easy name for your business and see whether it is free or someone has taken it.',
		`You rent ${ltr('.ir')} domains in your own name from an authorised seller that represents IRNIC.`,
		'The domain is connected to the computer the site is on, so that anyone who types it reaches your site.',
		'You renew the domain before its term ends; if it is not renewed, the site stops opening at that address and someone else may take it.'
	],
	yours: ['Choosing the domain name and renting it in your own name', 'Renewing the domain before its term ends', 'If you already have your own domain, tell us'],
	ours: ['Opening the site at its address with a secure lock, so the browser shows it as secure'],
	words: [
		{ term: 'Domain', meaning: 'The name people type in the browser to reach your site.' },
		{ term: ltr('.ir'), meaning: 'The ending of Iranian site addresses; IRNIC registers these domains.' },
		{ term: 'Renewal', meaning: 'Paying the domain rent again before its term ends.' }
	]
};

export const payment = {
	id: 'payment',
	title: 'How does online payment work?',
	short: 'Payment',
	answer: 'The customer pays on the gateway\'s secure page, and the gateway tells your site the result.',
	comparison: 'Like the card reader on the counter: you never see the customer\'s card, you only learn whether the payment went through.',
	steps: [
		'The customer taps "Buy and pay" on the site, and the site tells the payment gateway the amount.',
		'The customer goes to the gateway\'s page and types their card number and password there, not on your site.',
		'After paying, the gateway sends the customer back to your site.',
		'The site asks the gateway whether the money really arrived, for the same amount, and only then records the payment.'
	],
	yours: [
		'Topping up the business wallet from the wallet page; that payment goes through the same route',
		'Watching the wallet balance, because the cost of things like the assistant is taken from it'
	],
	ours: [
		'Connecting the site to the Zibal payment gateway',
		'Asking the gateway before recording any payment, so an incomplete or fake payment is not recorded',
		'Recording each payment only once, even if its news arrives twice',
		'Following up on payments left half done, for example when the customer closed the page'
	],
	words: [
		{ term: 'Payment gateway', meaning: 'The secure page of an authorised payment company, where the customer enters their card.' },
		{ term: 'Shaparak', meaning: 'The Central Bank system under which all the country\'s gateways and card readers work.' },
		{ term: 'Wallet', meaning: 'Credit you put in ahead of time, from which the cost of the site\'s work is deducted.' }
	],
	screen: { href: '/wallet', label: 'Wallet' }
};

export const sms = {
	id: 'sms',
	title: 'How does SMS work?',
	short: 'SMS',
	answer: 'The site gives the SMS text to an SMS service, and that service delivers it to the phone.',
	comparison: 'Like the post: you write the letter and the post office takes it to the door.',
	steps: [
		'Something happens on the site that needs an SMS: a customer wants to sign in with their phone number (if customer sign-in is on), or news reaches you and you have written your mobile number on the "Notifications" page.',
		'The site tidies the phone number and builds the SMS text.',
		'The site gives the number and the text to the SMS service.',
		'The service delivers the SMS to the phone through the mobile operator.'
	],
	yours: [
		'Writing your mobile number on the "Notifications" page, if you want the site\'s news to reach you by SMS too',
		'Telling us if an SMS did not reach a customer or you'
	],
	ours: [
		'Connecting the site to the SMS service',
		'Sending the sign-in code by SMS, when customer sign-in by phone number is on',
		'Sending your news by SMS, when a mobile number is written and the SMS service is connected',
		'The number and the customer\'s sign-in code are not written in the site\'s technical logs',
		'For now the cost of SMS is not taken from your wallet'
	],
	words: [
		{ term: 'SMS service', meaning: 'A company that takes SMS from the site and sends it to phones.' },
		{ term: 'Operator', meaning: 'The mobile company, such as Hamrah-e Avval or Irancell, that carries the SMS to the phone.' },
		{ term: 'Sign-in code', meaning: 'A few digits that arrive by SMS so it is clear the phone belongs to the customer.' }
	],
	screen: { href: '/settings/notify', label: 'Notifications' }
};

export const ai = {
	id: 'ai',
	title: 'How does the smart assistant work?',
	short: 'Assistant',
	answer: 'The assistant sends your question, together with your business details and the site\'s pages, to an AI model and brings you the answer.',
	comparison: 'Like a new secretary who only sees the files you hand over.',
	steps: [
		'In the dashboard you ask the assistant for something, for example "Write a page about our services".',
		'Before it is sent, phone numbers, emails and bank card numbers are taken out of the text and a marker is put in their place.',
		'The question is sent to the AI model along with the business details and the pages it needs.',
		'The answer comes back and the phone numbers, emails and card numbers go back in their places.',
		'If the assistant suggests a change to the site, that change is not made until you approve it.'
	],
	yours: [
		'Filling in the business details, so the assistant writes correctly',
		'Reading the assistant\'s suggestions and approving or rejecting them',
		'Not writing people\'s names in the question; names are not masked before sending',
		'Keeping the wallet topped up'
	],
	ours: [
		'Taking phone numbers, emails and bank card numbers out of the text before sending it to the model',
		'Sending the question to the model and bringing the answer; if one service is unavailable and another is connected, that one is tried',
		'Recording the cost of each question in the business wallet'
	],
	words: [
		{ term: 'AI model', meaning: 'A program that reads text and writes answers.' },
		{ term: 'Masking', meaning: 'Taking personal details out of the text before it is sent, and putting a marker in their place.' },
		{ term: 'Suggestion', meaning: 'A change the assistant wants to make to the site and that waits for your approval.' }
	],
	screen: { href: '/settings/brain', label: 'Business details' }
};

export const ladder = {
	id: 'ladder',
	title: 'What do page, section, block and layout mean?',
	short: 'Section and block',
	answer: 'Each page is made of several sections, each section has several blocks, and each block can be shown with a different layout.',
	comparison: 'Like a book: the page is one leaf, the sections are the rows of that leaf, the blocks are the pieces of each row (a heading, a photo, a list) and the layout is the way that piece is arranged.',
	steps: [
		'You make a page, for example the clinic\'s home page.',
		'You add the first section and put a "Page banner" block in it; this is the big heading and the call button.',
		'You add a second section for services and put a "Cards" block in it; each service is one card.',
		'You add a third section for contact and put the "Address and contact" block in it.',
		'If you do not like the shape of a block, you choose another layout in the same block and save.'
	],
	yours: ['Making the page and adding the sections', 'Choosing the blocks and writing the text and photos of each block', 'Choosing the layout of each block, if you want another shape'],
	ours: ['Showing each block with your site\'s look and colours', 'Keeping the page readable on phones and computers'],
	words: [
		{ term: 'Section', meaning: 'One row of the page; you can choose its background colour separately and several blocks sit in it.' },
		{ term: 'Block', meaning: 'A ready-made piece, such as a banner, text, cards or frequently asked questions; you only fill in its text and photo.' },
		{ term: 'Layout', meaning: 'The way a block is displayed; for example a banner can be centred or have the photo on one side.' }
	],
	screen: { href: '/e/page', label: 'Pages' }
};

export const bands = {
	id: 'bands',
	title: 'How do I choose a section\'s background colour?',
	short: 'Background colour',
	answer: 'Each section has a background colour, and changing it separates the sections so the page does not look uniform.',
	comparison: 'Like the coloured strip behind a shop\'s shelves: when the colour behind each shelf differs, the eye tells the shelves apart more easily.',
	steps: [
		'In the section you want, under "Section background colour", you choose one of the five options.',
		'"Same as page" is the default and shows the section with no background, the same colour as the page; for most sections this is enough.',
		'"Light" and "Soft" give a gentle background; use them to set apart a section that comes after, such as services or questions.',
		'"Brand colour" and "Inverse" make a section stand out; only for an important section such as a call to contact, and not more than once or twice on a page.',
		'Look at the preview; your site\'s theme draws the exact colour, and the small circles beside each option are only a rough sample.'
	],
	yours: ['Choosing each section\'s background colour', 'Looking at the preview before saving'],
	ours: ['Drawing the real colour from your site\'s brand colours and theme', 'Keeping the text readable on every background'],
	words: [
		{ term: 'Same as page', meaning: 'No separate background; the section has the page\'s own colour.' },
		{ term: 'Light and soft', meaning: 'Two gentle backgrounds to set sections apart without noise.' },
		{ term: 'Brand colour', meaning: 'A background in your brand colour, for emphasis.' },
		{ term: 'Inverse', meaning: 'A background opposite to the rest of the page, for a section that must be seen; its text stays readable in any case.' }
	],
	screen: { href: '/e/page', label: 'Pages' }
};

export const blocks = {
	id: 'blocks',
	title: 'Which blocks can I use?',
	short: 'Blocks',
	answer: 'The blocks come in five groups, and when you add a block you see the list in the same grouping.',
	comparison: 'Like a box of ready parts: each part does its own job and you set the parts side by side to build the page.',
	steps: [
		'Introduction: "Page banner", the big heading and main button at the start of the page.',
		'Content: "Text", "Cards", "Image and text", "Services and prices", "Frequently asked questions" and "Latest posts" (the blog\'s new posts).',
		'Images: "Image" (one photo with a caption), "Gallery" (several photos side by side) and "Before and after" (two photos to show the result of the work).',
		'Trust: "Staff" (introducing people with a photo and role) and "Client reviews" (sentences from happy customers).',
		'Contact and action: "Opening hours", "Address and contact", "Action buttons" (call, SMS or Bale), "Form" and "Online appointment".'
	],
	yours: ['Choosing the right block for each section', 'Filling in the text and photo of each block', 'Posting a before and after photo only with the customer\'s consent'],
	ours: ['Showing the list of your site\'s blocks with one short sentence for each', 'Delivering the form message to you and taking online appointments'],
	words: [
		{ term: 'Site header', meaning: 'The site name and menu at the top of every page; it does not go in a page\'s sections.' },
		{ term: 'Site footer', meaning: 'The note and links at the bottom of every page; it does not go in a page\'s sections either.' },
		{ term: 'Top and bottom of the page', meaning: 'The settings that set the header and footer once for the whole site.' }
	],
	screen: { href: '/settings/chrome', label: 'Top and bottom of the page' }
};

export const history = {
	id: 'history',
	title: 'Preview, history and publishing a page',
	short: 'Preview and publishing',
	answer: 'The preview shows the page before you save, the history keeps the saved versions, and "Published" decides whether a visitor sees the page.',
	comparison: 'Like dressing a shop window behind a curtain: first you look at it from outside, if it goes wrong you go back to the earlier arrangement, and when you are happy you draw the curtain back.',
	steps: [
		'On a large screen the preview is beside the form and refreshes itself with every change; on a small screen the "Preview" button opens it. You change the width with "Phone" and "Computer".',
		'The preview appears once you have written the page address, and it saves or publishes nothing.',
		'Every time you press "Save", a version stays in the "History", with the date and the name of whoever saved.',
		'"Restore" beside a version puts that version in the form, and nothing changes until you press "Save"; a message also says it is not saved yet.',
		'Turn on the "Published" switch and press save for everyone to see the page; until then you read "Draft" at the top of the page and a visitor does not see it.'
	],
	yours: ['Looking at the preview before saving', 'Restoring an earlier version and pressing "Save" if you want it', 'Turning on "Published" when the page is ready'],
	ours: ['Keeping the version of every save', 'Showing the page in the preview with the look of the real site'],
	words: [
		{ term: 'Preview', meaning: 'Seeing the page as a visitor sees it, before you save.' },
		{ term: 'History', meaning: 'The list of versions made with each save; the newest is at the top.' },
		{ term: 'Draft', meaning: 'A page that is saved but not yet published.' }
	],
	screen: { href: '/e/page', label: 'Pages' }
};

export const moduleBlocks = {
	id: 'moduleBlocks',
	title: 'Why is a block missing on my site?',
	short: 'Add-on blocks',
	answer: 'Some blocks are brought by a module, and they only appear in the block list when that module is switched on for your site.',
	comparison: 'Like the attachments of a machine: a special brush is only there if you bought that part.',
	steps: [
		'When you add a block, look at the groups in the list; a module\'s block comes in its own group, such as "Shop products" in the "Shop" group.',
		'If you do not see the group you want, its module is not in your site\'s version.',
		'A module block does what the module does; for example the products block shows the shop\'s published products with photos and prices.',
		'To have that block, ask us to switch the module on for your site.'
	],
	yours: ['Seeing which groups are in the list', 'Telling us which module you need'],
	ours: ['Switching the module on for your site', 'Adding the module\'s block to the block list'],
	words: [
		{ term: 'Module', meaning: 'A ready-made package of work, such as the shop or appointments, which can also bring new blocks.' },
		{ term: 'Module block', meaning: 'A block that is only seen when its module is on.' }
	]
};

export const price = {
	id: 'price',
	title: 'How do I change a price?',
	short: 'Price',
	answer: 'Change the price in the list of services and save.',
	comparison: 'Like a price tag in a shop: you stick the new one over the old.',
	steps: ['Open “Services” in the side menu.', 'Press the service you want.', 'Under “Price (text)” write what the customer should see and press “Save”.', 'Open the site on a phone; if the old price is still written on a page, edit that page too.'],
	yours: ['Writing the right, current price'],
	ours: ['Keeping the list of services and their appointments'],
	words: [
		{ term: 'Service', meaning: 'What a customer comes for and can book.' },
		{ term: 'Save', meaning: 'Keeping the change; nothing changes until you press it.' }
	],
	screen: { href: '/e/service', label: 'Services' }
};

export const hours = {
	id: 'hours',
	title: 'How do I change opening hours?',
	short: 'Hours',
	answer: 'Write the hours you take appointments in the booking settings.',
	comparison: 'Like the hours card in a window: the card must be right and you must be there.',
	steps: ['In the side menu open the advanced settings, then “Booking settings”.', 'Write the open days with start and end times and save.', 'If the hours are also written on a page or at the foot of the site, change them there too.'],
	yours: ['Writing your real hours'],
	ours: ['Offering free times only within them'],
	words: [
		{ term: 'Booking', meaning: 'Taking an appointment from the site.' },
		{ term: 'Foot of the site', meaning: 'The strip repeated under every page.' }
	],
	screen: { href: '/appointments/settings', label: 'Booking settings' }
};

export const photo = {
	id: 'photo',
	title: 'How do I change a photo?',
	short: 'Photo',
	answer: 'Edit the page, open the section with the photo and put the new one.',
	comparison: 'Like changing the picture in a frame: the frame stays.',
	steps: ['Open “Pages” and pick the page with the photo.', 'Press the line of the section with the photo to open it.', 'Choose the new photo and write in the alternative text what it shows.', 'Press “Save” and look at the page on a phone.'],
	yours: ['Using a photo you have the right to use', 'Asking permission from anyone seen in it'],
	ours: ['Making the photo light so it opens fast'],
	words: [
		{ term: 'Alternative text', meaning: 'One sentence about the photo, for someone who cannot see it.' },
		{ term: 'Section', meaning: 'One piece of a page, such as a text or a photo.' }
	],
	screen: { href: '/e/page', label: 'Pages' }
};

export const closeDay = {
	id: 'closeDay',
	title: 'How do I close for a day?',
	short: 'Closed day',
	answer: 'Save the day under “Closed days” so nobody books it.',
	comparison: 'Like crossing out a day in the appointment book.',
	steps: ['Open “Closed days”.', 'Choose the day and leave it as “Closed”.', 'Press “Save”.', 'If appointments are already booked for that day, tell those people yourself.'],
	yours: ['Saving closed days before they arrive', 'Telling people who already booked'],
	ours: ['Giving no new appointment on a closed day'],
	words: [
		{ term: 'Appointment', meaning: 'The time a customer booked to come.' },
		{ term: 'Save', meaning: 'Writing it into the site.' }
	],
	screen: { href: '/appointments/closed', label: 'Closed days' }
};

export const rent = {
	id: 'rent',
	needs: 'charges_building',
	title: 'How do I record the first month of rent and charge?',
	short: 'Rent and charge',
	answer: 'You enter the units and leases once, then each month you post it, record what was paid and remind those who owe.',
	comparison: 'Like a building\'s account book: what you wrote stays, and a mistake is put right with a reversing line.',
	steps: [
		'Add the building and write how to pay in it. Then in "Rent and charge", section "Leases", press "Set up at once" and make the units from the first number to the last.',
		'Copy your table of tenants from a spreadsheet and paste it there: unit, name, mobile, rent in toman, from, until. Correct the marked lines and save.',
		'Press "New month", write the month\'s shared cost, look at the "Preview" and then "Post the month".',
		'When money arrives press "Paid". For part of what is owed choose "Part of it" and write the amount. A wrong tap: press "Undo" within a few seconds; later, "Reverse" on the unit\'s account.',
		'For someone who still owes press "Remind" and then "Send". A tenant gets one reminder a week, and nothing is sent at night.'
	],
	yours: [
		'Entering rents and numbers correctly',
		'Recording each payment once you have seen the money arrive',
		'Telling tenants that the site keeps their name and number'
	],
	ours: [
		'Working out each unit\'s share and balance',
		'Keeping every money line: nothing is removed, a mistake is reversed',
		'Sending a reminder only when you ask, if the SMS service is connected'
	],
	words: [
		{ term: 'Shared charge', meaning: 'The building\'s common cost, split over the units; an empty unit\'s share is the owner\'s.' },
		{ term: 'Account', meaning: 'Every amount of a unit: what it should have paid and what it paid.' },
		{ term: 'Reversal', meaning: 'A line that cancels a wrong one without removing it.' }
	],
	screen: { href: '/charges', label: 'Rent and charge' }
};
