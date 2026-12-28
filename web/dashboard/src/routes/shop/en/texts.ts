import type { ModuleTexts } from '$lib/moduleTexts';

/** The English twin of ../texts.ts (same shape). */
export const TEXTS: ModuleTexts = {
	guides: {
		'/e/shop_category': { why: 'The categories of the shop\'s goods.', example: '"Phone cases" and "Chargers".', steps: ['Make a category', 'Define its properties', 'Publish'] },
		'/e/shop_product': { why: 'The goods you show on the site.', example: 'A black case with a photo and a price.', steps: ['Make the product', 'Add a photo and a price', 'Publish'] },
		'/e/shop_request': { why: 'Visitors\' purchase requests.', example: 'Someone asked for the black case.', steps: ['Open the request', 'Call them', 'Record the status'] },
		'/e/shop_order': { why: 'Buyers\' orders from the site.', example: 'Two cases by courier, paid by transfer.', steps: ['Open the order', 'Check the payment', 'Send the goods'] },
		'/e/shop_payment_claim': { why: 'Buyers who say they have paid.', example: 'Card ending 1234.', steps: ['Open the claim', 'Check the bank account', 'Find the order'] },
		'/e/shop_delivery_method': { why: 'The ways an order reaches the buyer, and their prices.', example: 'City courier, 60 thousand toman.', steps: ['Make the method', 'Set its price', 'Turn it on'] },
		'/e/shop_settings': { why: 'How orders are paid.', example: 'Card-to-card and the store\'s card number.', steps: ['Open the setting', 'Write the card number', 'Save'] },
		'/shop': { why: 'The shop\'s products with their photo, price and state. Click a product\'s card to edit it.', example: 'A black case, in stock and published.', related: 'Every product is in one category; visitors\' purchase requests arrive under "Purchase requests".', steps: ['Make a new product', 'Add a photo and a price', 'Publish'] },
		'/shop/categories': { why: 'Every product is in one category. The properties of the products of each category (such as colour or storage) are defined here too.', example: '"Phone cases" with the property "colour".', steps: ['Make a category', 'Define its properties', 'Publish'] },
		'/shop/requests': { why: 'Requests visitors sent from the site\'s purchase form. Each person\'s name, phone and message are their personal data.', example: 'Someone asked for the black case.', steps: ['Open the request', 'Call them', 'Record the status'] },
		'/shop/orders': { why: 'The orders from the site: what is new, who has paid and what to send today.', example: 'Order 1001, two cases by courier, paid card to card.', steps: ['Open a new order', 'Check the payment', 'Send it and record the state'] },
		'/shop/delivery': { why: 'The ways an order reaches the buyer, and the price of each.', example: 'City courier, 600,000 rials.', steps: ['Make the method', 'Set its price', 'Turn it on'] },
		'/shop/settings': { why: 'How orders are paid, and the message after ordering.', example: "Card to card with the store's card number.", steps: ['Turn a way to pay on', 'Write the card number', 'Save'] },
	},
	about: 'Products, categories and purchase requests.',
	needs: 'Before visitors can use the store, you need to enter and publish at least one category and one product.',
	feature: 'Shop'
};
