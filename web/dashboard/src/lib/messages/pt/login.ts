export const LOGIN = {
	title: 'Iniciar sessão',
	intro: 'Inicie sessão no painel para gerir o seu site.',
	codeTab: 'Código por SMS',
	passwordTab: 'Palavra-passe',
	codeUnavailable: 'Este site ainda não pode enviar códigos. Inicie sessão com o nome de utilizador e a palavra-passe.',
	tabsLabel: 'Método de início de sessão',
	phone: 'Número de telemóvel',
	phoneHint: 'De outro país: com o indicativo, por exemplo +34 612 345 678',
	badPhone: 'Esse número de telemóvel não é válido aqui. Verifique-o e, se for de outro país, escreva-o com o indicativo.',
	sendCode: 'Enviar código',
	codeSent: 'Se este número tiver uma conta, foi enviado um código de início de sessão por SMS (e para a sua aplicação de mensagens, se a tiver associado).',
	code: 'Código de início de sessão',
	codeHint: '6 dígitos; válido durante 5 minutos.',
	resend: 'Enviar novamente',
	resendIn: (s: string) => `Enviar novamente (${s} s)`,
	otherNumber: 'Outro número',
	passwordNeeded: 'Esta conta também precisa da palavra-passe para iniciar sessão.',
	wrongCode: (left: number) => `Esse código não está certo. Ainda pode tentar ${left} ${left === 1 ? 'vez' : 'vezes'}.`,
	wrongPassword: (left: number) =>
		`Essa palavra-passe não está certa. Ainda pode tentar ${left} ${left === 1 ? 'vez' : 'vezes'}.`,
	username: 'Nome de utilizador',
	password: 'Palavra-passe',
	againTitle: 'A sessão terminou: entre novamente',
	againSelf: 'Depois de entrar, é guardado sozinho; o que escreveu continua no lugar.',
	againDone: 'Entrou. Carregue outra vez no mesmo botão.',
	againText: 'Depois de entrar, carregue outra vez no mesmo botão; o que escreveu continua no lugar.',
	againOther: 'Entrou com outra conta; a página foi aberta de novo.',
	later: 'Mais tarde',
	submit: 'Iniciar sessão',
	forgot: 'Esqueceu-se da palavra-passe? Peça ao proprietário do site uma nova ligação de acesso.'
};

export const PROBLEMS: Record<string, string> = {
	'auth.invalid_phone': LOGIN.badPhone,
	'auth.code_invalid': 'Este código já não é válido. Peça um novo.',
	'auth.code_wrong': 'Esse código não está certo.',
	'auth.code_burnt': 'O código foi introduzido incorretamente demasiadas vezes e foi anulado. Peça um novo.',
	'auth.too_many_codes': 'Foram pedidos demasiados códigos para este número. Tente novamente daqui a pouco ou inicie sessão com a palavra-passe.',
	'auth.code_unavailable': 'Este site não pode enviar códigos neste momento. Inicie sessão com a palavra-passe.',
	'auth.password_required': LOGIN.passwordNeeded,
	'auth.password_wrong': 'Essa palavra-passe não está certa.',
	'auth.phone_taken': 'Este número está registado noutro utilizador.'
};
