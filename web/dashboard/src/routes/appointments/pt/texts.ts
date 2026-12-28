import type { ModuleTexts } from '$lib/moduleTexts';

/** The Portuguese twin of ../texts.ts (same shape). */
export const TEXTS: ModuleTexts = {
	guides: {
		'/e/location': { why: 'Os locais onde dá marcações.', example: 'O consultório de Lisboa.', steps: ['Registe o local', 'Adicione os serviços', 'Defina o horário de funcionamento'] },
		'/e/service': { why: 'Aquilo para que um cliente faz uma marcação.', example: '«Consulta de revisão», 30 minutos.', steps: ['Crie o serviço', 'Defina a duração', 'Associe-o a um profissional'] },
		'/e/provider': { why: 'A pessoa que presta o serviço.', example: 'Uma pessoa de exemplo.', steps: ['Registe o nome', 'Associe os seus serviços', 'Defina o seu horário'] },
		'/e/provider_service': { why: 'Quem presta que serviço.', example: 'Pessoa de exemplo: um serviço.', steps: ['Escolha o profissional', 'Escolha o serviço', 'Guarde'] },
		'/e/resource_pool': { why: 'Recursos partilhados que precisam de marcação.', example: 'Uma sala ou uma unidade dentária.', steps: ['Crie o grupo', 'Adicione as unidades', 'Associe-o a um serviço'] },
		'/e/resource_unit': { why: 'Cada unidade de um grupo de recursos.', example: 'Unidade dentária número 2.', steps: ['Escolha o grupo', 'Escreva o nome da unidade', 'Guarde'] },
		'/e/service_requirement': { why: 'O recurso de que um serviço precisa.', example: 'Um implante precisa de uma unidade dentária.', steps: ['Escolha o serviço', 'Escolha o recurso', 'Guarde'] },
		'/e/availability_rule': { why: 'Horário de trabalho que se repete.', example: 'Sábados das 9 às 13.', steps: ['Escolha o dia', 'Indique a hora de início e de fim', 'Guarde'] },
		'/e/availability_override': { why: 'Uma exceção para um dia em particular.', example: 'Quinta-feira está fechado.', steps: ['Escolha a data', 'Escolha aberto ou fechado', 'Guarde'] },
		'/e/booking': { why: 'Todas as marcações que foram feitas.', example: 'A marcação das 10 horas de sábado.', steps: ['Encontre a marcação', 'Veja os detalhes', 'Atualize o estado'] },
		'/e/booking_settings': { why: 'As regras para aceitar marcações.', example: 'Com quantos dias de antecedência se dão marcações.', steps: ['Abra a definição', 'Altere o número', 'Guarde'] },
		'/appointments': { why: 'As marcações de hoje e dos dias seguintes.', example: 'Vê que as 11 horas estão livres.', steps: ['Escolha o dia', 'Abra a marcação', 'Marque como presente ou ausente'] },
		'/appointments/closed': { why: 'Feche um dia em que estiver ausente.', example: 'Amanhã está fechado.', steps: ['Escolha o dia', 'Escolha fechado ou aberto', 'Guarde'] },
		'/appointments/settings': { why: 'As mensagens SMS e as regras de marcação.', example: 'Um lembrete um dia antes.', steps: ['Altere a opção', 'Veja o texto', 'Guarde'] },
	},
	about: 'Marcações online, dias de funcionamento, médicos ou especialistas e serviços.',
	needs: 'Antes de os visitantes poderem fazer marcações, tem de indicar uma filial, um serviço, um médico ou especialista e o horário de funcionamento.',
	feature: 'Marcações'
};
