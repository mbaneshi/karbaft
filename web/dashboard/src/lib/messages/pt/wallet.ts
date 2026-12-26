import { MAX_TOPUP_RIAL, MIN_TOPUP_RIAL } from '../../walletLimits';

export const WALLET = {
	nav: 'Carteira',
	title: 'Carteira',
	topupTitle: 'Carregar saldo',
	amount: 'Montante (rial)',
	hint: `Mínimo de ${MIN_TOPUP_RIAL.toLocaleString('pt-PT')} e máximo de ${MAX_TOPUP_RIAL.toLocaleString('pt-PT')} rial. Depois de pagar na plataforma Zibal, regressa a esta página.`,
	submit: 'Pagar',
	tooLow: `O montante tem de ser, no mínimo, ${MIN_TOPUP_RIAL.toLocaleString('pt-PT')} rial.`,
	tooHigh: `O montante tem de ser, no máximo, ${MAX_TOPUP_RIAL.toLocaleString('pt-PT')} rial.`,
	thenFeature: 'Depois de o pagamento ser confirmado, regressa à funcionalidade.',
	backToFeature: 'Voltar à funcionalidade',
	status: {
		ok: 'O pagamento foi confirmado e o saldo da carteira aumentou.',
		failed: 'O pagamento não foi concluído ou foi cancelado. Nada foi cobrado.',
		mismatch: 'O montante pago não corresponde ao montante pedido; não foi adicionado saldo. Contacte o suporte.',
		pending: 'O resultado do pagamento ainda não é claro; será verificado novamente de forma automática dentro de alguns minutos.',
		unknown: 'Este pagamento não foi reconhecido.'
	} as Record<string, string>
};
