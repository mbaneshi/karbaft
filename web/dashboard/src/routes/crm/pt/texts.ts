import type { ModuleTexts } from '$lib/moduleTexts';

/** The Portuguese twin of ../texts.ts (same shape). */
export const TEXTS: ModuleTexts = {
	guides: {
		'/e/crm_business': { why: 'As empresas e consultórios com quem trabalha; cada cliente ou contacto é uma empresa.', example: 'Uma farmácia parceira.', related: 'Cada empresa tem os seus próprios contactos e oportunidades de venda, e cada oportunidade tem as suas atividades.', steps: ['Registe a empresa', 'Adicione o seu contacto', 'Crie uma oportunidade de venda'] },
		'/e/crm_contact': { why: 'As pessoas de cada empresa: nome, função e forma de as contactar.', example: 'O responsável de compras de uma empresa.', related: 'Cada contacto pertence a uma empresa; registe primeiro a empresa.', steps: ['Registe o nome e os dados de contacto', 'Associe-os a uma empresa', 'Anote as atividades'] },
		'/e/crm_opportunity': { why: 'Cada possível negócio com uma empresa e a fase em que está.', example: 'Uma proposta de preço de um site para um escritório de advogados.', related: 'Cada oportunidade pertence a uma empresa; o funil mostra as mesmas oportunidades em colunas por fase.', steps: ['Crie a oportunidade', 'Defina a fase', 'Registe o acompanhamento'] },
		'/e/crm_activity': { why: 'Chamadas, reuniões e acompanhamentos de cada oportunidade de venda, feitos ou por fazer.', example: '«Ligar no sábado».', related: 'Cada atividade pertence a uma oportunidade de venda, e cada oportunidade a uma empresa.', steps: ['Escreva a atividade', 'Defina uma data', 'Guarde'] },
		'/crm': { why: 'As mesmas oportunidades de venda em colunas por fase; mova os cartões.', example: 'Três propostas estão à espera de resposta.', related: 'Cada cartão é uma oportunidade de venda; uma fase alterada aqui também muda na lista de oportunidades.', steps: ['Veja as colunas', 'Mova a oportunidade', 'Defina um acompanhamento'] },
		'/sales': { why: 'Todas as oportunidades de venda de relance, com cidade, telefone, fase e próximo acompanhamento.', example: 'Duas clínicas precisam de acompanhamento hoje.', related: 'São as mesmas oportunidades do funil; para mudar a fase, abra a oportunidade ou vá ao funil.', steps: ['Veja as que estão em atraso', 'Filtre por fase ou cidade', 'Abra a oportunidade'] },
	},
	about: 'Gestão completa de clientes: empresas, contactos, oportunidades de venda e funil.',
	feature: 'Clientes',
	inboxSources: { crm_outreach_draft: 'Mensagem pronta a enviar', crm_unreadable_no: 'Registo ilegível' }
};
