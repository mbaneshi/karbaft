import type { ModuleTexts } from '$lib/moduleTexts';

/** The Portuguese twin of ../texts.ts (same shape). */
export const TEXTS: ModuleTexts = {
	guides: {
		'/e/shop_category': { why: 'As categorias dos artigos da loja.', example: '«Capas de telemóvel» e «Carregadores».', steps: ['Crie uma categoria', 'Defina as suas propriedades', 'Publique'] },
		'/e/shop_product': { why: 'Os artigos que mostra no site.', example: 'Uma capa preta com fotografia e preço.', steps: ['Crie o produto', 'Adicione uma fotografia e um preço', 'Publique'] },
		'/e/shop_request': { why: 'Os pedidos de compra dos visitantes.', example: 'Alguém pediu a capa preta.', steps: ['Abra o pedido', 'Ligue-lhes', 'Registe o estado'] },
		'/e/shop_order': { why: 'As encomendas dos compradores feitas no site.', example: 'Duas capas por estafeta, pagas por transferência.', steps: ['Abra a encomenda', 'Confirme o pagamento', 'Envie os artigos'] },
		'/e/shop_payment_claim': { why: 'Compradores que dizem já ter pago.', example: 'Cartão terminado em 1234.', steps: ['Abra a declaração', 'Verifique a conta bancária', 'Encontre a encomenda'] },
		'/e/shop_delivery_method': { why: 'As formas de a encomenda chegar ao comprador e os respetivos preços.', example: 'Estafeta na cidade, 5 €.', steps: ['Crie o método', 'Defina o preço', 'Ative-o'] },
		'/e/shop_settings': { why: 'Como as encomendas são pagas.', example: 'Transferência entre cartões e o número do cartão da loja.', steps: ['Abra a definição', 'Escreva o número do cartão', 'Guarde'] },
		'/shop': { why: 'Os produtos da loja com fotografia, preço e estado. Clique no cartão de um produto para o editar.', example: 'Uma capa preta, em stock e publicada.', related: 'Cada produto está numa categoria; os pedidos de compra dos visitantes chegam a «Pedidos de compra».', steps: ['Crie um produto novo', 'Adicione uma fotografia e um preço', 'Publique'] },
		'/shop/categories': { why: 'Cada produto está numa categoria. As propriedades dos produtos de cada categoria (como a cor ou o armazenamento) também se definem aqui.', example: '«Capas de telemóvel» com a propriedade «cor».', steps: ['Crie uma categoria', 'Defina as suas propriedades', 'Publique'] },
		'/shop/requests': { why: 'Pedidos que os visitantes enviaram pelo formulário de compra do site. O nome, o telefone e a mensagem de cada pessoa são dados pessoais.', example: 'Alguém pediu a capa preta.', steps: ['Abra o pedido', 'Ligue-lhes', 'Registe o estado'] },
		'/shop/orders': { why: 'As encomendas do site: o que é novo, quem já pagou e o que enviar hoje.', example: 'Encomenda 1001, duas capas por estafeta, pagas por transferência.', steps: ['Abra uma encomenda nova', 'Confirme o pagamento', 'Envie-a e registe o estado'] },
		'/shop/delivery': { why: 'As formas de a encomenda chegar ao comprador e o preço de cada uma.', example: 'Estafeta na cidade, 6 €.', steps: ['Crie o método', 'Defina o preço', 'Ative-o'] },
		'/shop/settings': { why: 'Como as encomendas são pagas e a mensagem depois de encomendar.', example: 'Transferência entre cartões com o número do cartão da loja.', steps: ['Ative uma forma de pagamento', 'Escreva o número do cartão', 'Guarde'] },
	},
	about: 'Produtos, categorias e pedidos de compra.',
	needs: 'Antes de os visitantes poderem usar a loja, tem de indicar e publicar pelo menos uma categoria e um produto.',
	feature: 'Loja'
};
