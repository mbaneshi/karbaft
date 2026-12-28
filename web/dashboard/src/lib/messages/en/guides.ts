/** English twin of ../guides.ts: what each screen is for, keyed by the dashboard address. */
export const GUIDES = {
	'/': { why: 'An overview of your work today.', example: 'For example, two new requests have come in and one SMS failed.', steps: ['Look at the alert cards', 'Tap each item', 'Finish the job right there'] },
	'/guide': { why: 'Short how-to lessons, inside this site.', example: 'For example, "How do I write my first post".', steps: ['Choose a topic', 'Read the short lesson', 'Do the same task'] },
	'/e/page': { why: 'The fixed pages of the site, like "About us".', example: 'Clinic: an "Implant services" page.', steps: ['Make a new page', 'Write the text and sections', 'Publish'] },
	'/e/post': { why: 'News and articles that bring visitors in.', example: 'Clinic: "Care after an implant".', steps: ['Make a new post', 'Write the title and text', 'Publish'] },
	'/e/faq_item': { why: 'Questions that customers ask a lot.', example: '"Does an implant hurt?" and its short answer.', steps: ['Write the question', 'Give a plain answer', 'Publish'] },
	'/e/lead': { why: 'People who sent a request from the site.', example: 'Maryam left her number for a check-up.', steps: ['Open the new request', 'Call them', 'Record the status'] },
	'/e/kb_source': { why: 'The texts the assistant answers from.', example: 'A price sheet and opening hours.', steps: ['Add the text', 'Save', 'Ask the assistant'] },
	'/e/fleet_customer_site': { why: 'The sites we host for customers.', example: 'A clinic\'s site on a server.', steps: ['Record the site', 'Write the domain', 'Check its status'] },
	'/e/fleet_site_request': { why: 'Requests to build a new site.', example: 'A request waiting for approval.', steps: ['Open the request', 'Review it', 'Approve'] },
	'/channels': { why: 'SMS and Bale conversations with customers, with each message\'s real stage.', example: 'You text a customer and see "Delivered".', steps: ['Start a new conversation or open one', 'Write the message and send it', 'Read the mark beside the message'] },
	'/charges': { why: 'Each month\'s rent and shared charge: who should pay, who has, and who still owes.', example: 'Unit 3 paid by card transfer and you press "Paid".', steps: ['Add the building, units, tenants and leases', 'Preview the new month and post it', 'Record payments and remind those who owe'] },
	'/bazdid': { why: 'How many people came to your site and which pages they saw, without cookies.', example: 'Most visits are from phones.', steps: ['Choose the period', 'See the most visited pages', 'Improve those'] },
	'/inbox': { why: 'Everything waiting for your decision, in one place.', example: 'An assistant proposal to change a page.', steps: ['Read the item', 'Approve or reject', 'Open its own screen if you need to'] },
	'/agent': { why: 'Say in plain words what change you want.', example: '"Move the services section up".', steps: ['Write the request', 'Look at the suggestion', 'Approve or reject'] },
	'/files': { why: 'Your photos and files.', example: 'A photo of the office for the front page.', steps: ['Upload the file', 'Find it', 'Use it on a page'] },
	'/languages': { why: 'The other languages your site is offered in.', example: 'Switching on English for a foreign customer.', steps: ['Switch the language on', 'Go to "Translations"', 'Write the translation and publish'] },
	'/translations': { why: 'Opens the site to visitors in another language too, without changing its own text.', example: 'The home page title and menu in English.', steps: ['Choose the language', 'Write the translation beside the original text', 'Save and publish'] },
	'/outbox': { why: 'SMS and messages that were not sent.', example: 'One failed SMS.', steps: ['Look at the failed ones', 'Read the reason', 'Send again'] },
	'/daftar': { why: 'All of the site\'s data, table by table.', example: 'Seeing all the requests of one month.', steps: ['Choose the table', 'Filter', 'Open a row'] },
	'/modules': { why: 'Turn the site\'s features on or off.', example: 'Turn the shop off.', steps: ['Find the feature', 'Turn it on or off', 'Check the menu again'] },
	'/colleagues': { why: 'The people who work in the dashboard, and how much each may do.', example: 'A secretary who sees only requests and appointments.', steps: ['Add the colleague', 'Hand them the sign-in link', 'Switch them off when they leave'] },
	'/end-users': { why: 'Visitors who signed in to the site with an SMS code (not dashboard managers).', example: 'A customer who signed in with a mobile number.', steps: ['See the list', 'Find the user', 'If they ask, delete their data'] },
	'/control': { why: 'Everything you need to see to run Karbaft, in one place.', example: 'For example, one site request is waiting for your accept and one server has gone silent.', steps: ['Look at "Waiting for a decision" first', 'Find the server or site that is not ready', "Follow each block's link to its full screen"] },
	'/overview': { why: 'The health, version, backup and services of this site itself.', example: 'For example, last night\'s backup was taken and SMS is not connected yet.', steps: ['Look at the health and the version', 'Find the service that is not connected', 'Tap it and connect it'] },
	'/fleet': { why: 'The state of the servers and customer sites.', example: 'One server\'s disk is nearly full.', steps: ['Look at the server', 'Find the site that is not ready', 'Follow it up'] },
	'/fleet/requests': { why: 'Building a new site for a customer.', example: 'A demo for a beauty salon.', steps: ['Make the request', 'Approve', 'Send the sign-in link'] },
	'/usage': { why: 'SMS and AI usage.', example: 'The cost of each SMS and each assistant reply.', steps: ['Look at the ledger', 'Read each service\'s usage', 'Top up the wallet if needed'] },
	'/wallet': { why: 'The prepaid credit for services.', example: 'A top-up for SMS.', steps: ['See the balance', 'Enter the amount', 'Top up'] },
	'/plans': { why: 'The subscriptions you sell to the site\'s users.', example: 'A monthly subscription to a course.', steps: ['Make a plan', 'Set the price', 'Publish'] },
	'/account': { why: 'Your account and password.', example: 'Changing the password.', steps: ['See your details', 'Set a new password', 'Save'] },
	'/settings/site': { why: 'The site\'s name, logo and contact details.', example: 'Changing the logo.', steps: ['Set the name and logo', 'Write the contact details', 'Save'] },
	'/settings/theme': { why: 'The site\'s colours and look.', example: 'Your own brand colour.', steps: ['Choose the colour', 'Look at the preview', 'Save'] },
	'/settings/chrome': { why: 'The site\'s top and bottom menus.', example: 'Adding "Contact" to the menu.', steps: ['Add the link', 'Arrange the order', 'Save'] },
	'/settings/brain': { why: 'What the assistant knows about your business.', example: 'Services, opening hours and tone.', steps: ['Fill in the details', 'Save', 'Try the assistant'] },
	'/settings/notify': { why: 'Where the news of new requests goes.', example: 'A message for every lead.', steps: ['Choose the channel', 'Connect it', 'Save'] }
};

export const GUIDE_UI = { what: 'What is this page?', gotIt: 'Got it', example: 'Example:' };

export const NOTIFY_SHOP_GUIDE = { why: 'Where the news of new orders and requests goes.', example: 'A Bale message for every new order or lead.', steps: ['Choose the channel', 'Connect it', 'Save'] };
