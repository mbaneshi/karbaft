export const OUTBOX = {
	nav: 'Envios falhados',
	title: 'Envios falhados',
	intro:
		'Os SMS que o site envia aos seus utilizadores (como lembretes de marcações) e as mensagens que envia para a sua aplicação de mensagens ficam aqui se não chegarem após várias tentativas. «Enviar novamente» envia a mesma mensagem outra vez. O texto das mensagens não é mostrado, para proteger a privacidade.',
	total: (n: number) => `${n} ${n === 1 ? 'envio falhado' : 'envios falhados'}`,
	undelivered: (n: number) => `${n} ${n === 1 ? 'SMS dos últimos 7 dias enviado mas não recebido' : 'SMS dos últimos 7 dias enviados mas não recebidos'}`,
	notArrived: 'Não recebido',
	notKnown: 'Não se sabe se chegou',
	/** Above "send again" on such a message. */
	askFirst: 'Não houve resposta e pode ter chegado. Pergunte primeiro: se a enviar novamente, pode chegar duas vezes.',
	noResend: 'Não é reenviado automaticamente. Se for importante, telefone.',
	empty: 'Não há envios falhados.',
	waitingTitle: 'Nada falhou definitivamente, mas nem tudo chegou ainda.',
	waiting: (n: string, since: string) => `${n} mensagem(ns) ainda não enviada(s); será(ão) tentada(s) novamente (a mais antiga desde ${since}).`,
	emptyText: 'Se uma mensagem não chegar após várias tentativas, aparecerá aqui.',
	channel: 'Canal',
	recipient: 'Destinatário',
	created: 'Registado em',
	failed: 'Última tentativa',
	attempts: 'Tentativas',
	error: 'Detalhes do erro',
	reason: 'Motivo',
	retry: 'Enviar novamente',
	retried: 'A mensagem foi colocada de novo na fila de envio.',
	expired: 'O texto da mensagem foi apagado pela política de retenção, por isso não pode ser reenviada.',
	channels: {
		bale: 'Bale',
		sms: 'SMS'
	}
};

export const OUTBOX_RETRY_ERRORS = {
	'outbox.not_failed': 'Esta mensagem já não está falhada.',
	'outbox.body_removed': 'O texto da mensagem foi apagado pela política de retenção, por isso não pode ser reenviada.',
	'do_not_contact': 'Esta pessoa pediu para não ser contactada, por isso a mensagem não é reenviada.',
	'unreadable_no': 'Há um registo que não se consegue ler e que pode dizer «não contactar». Até ser corrigido, esta mensagem não é reenviada.'
};
