export const PAGE_PREVIEW = {
	title: 'Pré-visualização da página',
	width: 'Largura da pré-visualização',
	phone: 'Telemóvel',
	desktop: 'Computador',
	loading: 'A carregar a página…',
	failed: 'A pré-visualização não está disponível; a sua edição continua aberta.',
	incomplete: 'Uma parte ainda não está completa; a pré-visualização atualiza quando estiver.',
	badField: (n: string, block: string, field: string) => `Na secção ${n}, «${block}», o campo «${field}» não está correto.`,
	more: (n: string) => `E mais ${n}.`,
	stale: 'A imagem abaixo é anterior a esta alteração.',
	open: 'Pré-visualizar'
};

export const movedTo = (name: string, n: string) => `«${name}» passou para a posição ${n}.`;
