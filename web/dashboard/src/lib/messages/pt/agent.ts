import type { DocumentNote } from '$lib/types';
import { rial } from '../format';

export const AGENT = {
	nav: 'Assistente',
	intro: 'Diga por palavras simples o que pretende. O assistente propõe alterações e nada é publicado sem a sua aprovação.',
	send: 'Enviar',
	thinking: 'O assistente está a escrever uma resposta…',
	message: 'A sua mensagem',
	messageHint: 'Enter envia; Shift+Enter inicia uma nova linha.',
	messageHintTouch: 'Enter inicia uma nova linha; use o botão de enviar.',
	secondsUnit: 's',
	conversation: 'Conversa',
	you: 'Eu',
	assistant: 'Resposta do assistente',
	newConversation: 'Nova conversa',
	past: 'Conversas anteriores',
	untitled: 'Conversa sem título',
	retry: 'Tentar novamente',
	noPast: 'Ainda não tem conversas.',
	pastKept: 'As suas 20 conversas mais recentes, incluindo as do Bale e as do editor de páginas. Cada uma é guardada durante 90 dias.',
	emptyTitle: 'O que gostaria de pedir ao assistente?',
	emptyText: 'Experimente um destes exemplos ou escreva o seu próprio pedido.',
	preview: 'Pré-visualização',
	previewTab: 'Abrir num novo separador',
	recorded: 'Registado com a sua aprovação.',
	seeRecord: 'Ver',
	editRecord: 'Editar',
	otherFields: 'Outros campos',
	savedEdit: 'O que escreveu foi guardado.',
	oldWaits: 'A proposta anterior ainda está à espera; recuse-a em:',
	recordChanged: 'Este registo mudou depois da proposta. É assim que está agora; nada foi substituído.',
	refused: 'Recusada; nada mudou. Se alguma coisa devia ser diferente, escreva-o.',
	whoApproves: 'A aprovação cabe ao gestor principal do site.',
	notWaiting: 'Esta proposta não está na lista de espera.',
	notShown: 'Não foi possível mostrar esta proposta aqui.',
	approve: 'Aprovar e publicar',
	reject: 'Rejeitar',
	before: 'Antes',
	after: 'Proposto',
	added: 'Adicionado',
	removed: 'Removido',
	moved: 'Movido',
	published: 'Publicado',
	rejected: 'Rejeitado',
	viewPage: 'Ver página',
	pending: 'Sugestões pendentes',
	pendingIntro: 'Reveja as alterações antes de serem publicadas e depois aprove-as ou rejeite-as.',
	proposed: 'A aguardar aprovação',
	fromFile: 'Com base num ficheiro anexado',
	stale: 'Desatualizada',
	fieldTitle: 'Título',
	fieldSlug: 'Endereço',
	fieldPublished: 'Publicado',
	yes: 'Sim',
	no: 'Não',
	otherOps: 'Outras ações sem pré-visualização',
	newPiece: 'Novo conteúdo',
	version: 'versão',
	toVersion: 'para',
	viewLabel: 'Vista da resposta',
	viewShow: 'Mostrar a vista',
	viewOlder: 'Esta vista é gerada a partir dos seus dados de cada vez que é aberta.',
	viewNow: 'Estes valores foram lidos agora dos seus dados; o assistente não os viu nem os escreveu.',
	viewFailed: 'Não é possível mostrar esta vista.',
	viewEmptyTitle: 'Ainda não há dados para esta vista',
	viewEmptyText: 'Serão mostrados aqui assim que existirem.',
	attach: 'Anexar um documento',
	attachNotice: 'O texto do documento é enviado ao assistente apenas com esta mensagem; as perguntas seguintes não o veem. O ficheiro em si permanece em Ficheiros.',
	detach: 'Remover o documento',
	attachNoRoom: 'Não há memória livre suficiente para ler um ficheiro neste momento. Tente novamente mais tarde.',
	attachPicture: 'Anexar uma imagem',
	pictureNotice: 'A imagem é enviada tal como está para o modelo online; o texto que contém não é ocultado. Uma imagem é guardada com os ficheiros desta conversa, como um documento; as imagens anteriores ficam em Ficheiros.',
	pictureAttaching: 'A carregar a imagem…',
	detachPicture: 'Remover a imagem',
	pictureAttached: 'Imagem anexada'
};

export const AGENT_EXAMPLES = [
	'Crie uma página «Sobre nós» com uma breve apresentação do negócio.',
	'Torne o título da página inicial mais caloroso e mais curto.',
	'Sugira três perguntas frequentes sobre o horário de funcionamento e as formas de contacto.'
];

export const assistantOff = (owner: boolean, operator: string) =>
	owner
		? `O assistente ainda não está ativado neste site; peça ${operator ? 'a ' + operator : 'ao seu fornecedor de serviços'} que o ative.`
		: 'O assistente ainda não está ativado neste site; fale com o gestor do site.';

export const useExampleLabel = (t: string) => `Escrever este pedido: ${t}`;

export const viewNth = (n: number) => `Vista da resposta ${n}`;

export const attachedName = (name: string) => `Documento anexado: ${name}`;
const NOTES: Record<DocumentNote, (count: number) => string> = {
	picture_pages: (count) =>
		count === 1 ? '1 página era uma imagem e não foi lida.' : `${count} páginas eram imagens e não foram lidas.`,
	picture_text: () => 'O texto dentro de imagens não é lido.',
	headers_footers: () => 'Os cabeçalhos e rodapés não foram lidos.',
	footnotes: () => 'As notas de rodapé não foram lidas.',
	comments: () => 'Os comentários não foram lidos.',
	hidden_sheets: () => 'As folhas ocultas também foram lidas.',
	hidden_rows: () => 'As linhas ou colunas ocultas também foram lidas.'
};
export const documentNote = (kind: DocumentNote, count = 0) => NOTES[kind](count);
export const documentTooLarge = (bytes: number) =>
	`O documento tem de ter menos de ${(Math.floor((bytes / 1048576) * 10) / 10).toLocaleString('pt-PT')} MB.`;
export const attachLimit = (bytes: number) => `Até cerca de ${(Math.floor((bytes / 1048576) * 10) / 10).toLocaleString('pt-PT')} MB`;
export const readPages = (read: number, total: number) => `Só foram lidas as páginas 1 a ${read} de ${total}.`;
export const readStart = (chars: number) => `Só foi lido o início do documento (${chars.toLocaleString('pt-PT')} carateres).`;

export const stoppedReply = (charged?: number) => {
	const cost =
		charged === undefined
			? 'Não é possível mostrar aqui o montante retirado da carteira; consulte a página da carteira.'
			: charged === 0
				? 'Nada foi retirado da carteira por esta mensagem.'
				: `${rial(charged)} foram retirados da carteira por esta mensagem.`;
	return `O assistente foi interrompido a meio e a resposta não ficou concluída. ${cost} Envie novamente a mensagem quando estiver a funcionar.`;
};
