export const LOGIN = {
	title: 'Sign in',
	intro: 'Sign in to the dashboard to manage your site.',
	codeTab: 'SMS code',
	passwordTab: 'Password',
	codeUnavailable: 'This site cannot send codes yet. Sign in with your username and password.',
	tabsLabel: 'Sign-in method',
	phone: 'Mobile number',
	phoneHint: 'From another country: with its country code, e.g. +351 912 345 678',
	badPhone: 'That mobile number is not valid here. Check it, and write a number from another country with its country code.',
	sendCode: 'Send code',
	codeSent: 'If this number has an account, a sign-in code was sent by SMS (and to your messenger, if you linked one).',
	code: 'Sign-in code',
	codeHint: '6 digits; valid for 5 minutes.',
	resend: 'Send again',
	resendIn: (s: string) => `Send again (${s} s)`,
	otherNumber: 'Another number',
	passwordNeeded: 'This account also needs its password to sign in.',
	wrongCode: (left: number) => `That code is not right. You can try ${left} more time${left === 1 ? '' : 's'}.`,
	wrongPassword: (left: number) =>
		`That password is not right. You can try ${left} more time${left === 1 ? '' : 's'}.`,
	username: 'Username',
	password: 'Password',
	againTitle: 'Your session ended: sign in again',
	againSelf: 'Once you have signed in it is saved by itself; what you wrote is still there.',
	againDone: 'Signed in. Press the same button again.',
	againText: 'Once you have signed in, press the same button again; what you wrote is still there.',
	againOther: 'You signed in with another account, so the page was opened anew.',
	later: 'Later',
	submit: 'Sign in',
	forgot: 'Forgot your password? Ask the site owner for a new sign-in link.'
};

export const PROBLEMS: Record<string, string> = {
	'auth.invalid_phone': LOGIN.badPhone,
	'auth.code_invalid': 'This code is no longer valid. Get a new one.',
	'auth.code_wrong': 'That code is not right.',
	'auth.code_burnt': 'The code was entered wrongly too many times and is void. Get a new one.',
	'auth.too_many_codes': 'Too many codes were requested for this number. Try again shortly, or sign in with a password.',
	'auth.code_unavailable': 'This site cannot send codes right now. Sign in with a password.',
	'auth.password_required': LOGIN.passwordNeeded,
	'auth.password_wrong': 'That password is not right.',
	'auth.phone_taken': 'This number is registered to another user.'
};
