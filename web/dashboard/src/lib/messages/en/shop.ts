/** English twin of routes/shop/messages.ts (same shape). */
export const SHOP = {
	products: 'Products',
	categories: 'Product categories',
	requests: 'Purchase requests',
	off: 'The shop is not switched on for this site.',

	newProduct: 'New product',
	firstProduct: 'Add the first product',
	newCategory: 'New category',
	firstCategory: 'Make the first category',

	search: 'Search products',
	searchHint: "Write the product's name or code.",
	category: 'Category',
	allCategories: 'All categories',
	list: 'Product list',
	count: (n: string) => `${n} products`,
	countOf: (shown: string, all: string) => `${shown} of ${all} products`,
	capped: (n: string) => `Only the loaded products (the ${n} newest) are here, and the category filter shows only these. To find the rest, search for their name or code.`,

	inStock: 'In stock',
	outOfStock: 'Out of stock',
	noCategory: 'No category',

	emptyTitle: 'You have no products yet',
	emptyText: 'Add a product with its name, photo and price. It is not shown on the site until you switch "Publish" on.',
	needCategoryTitle: 'Make a category first',
	needCategoryText: 'Every product is in one category, for example "Phone cases". Make the category, then add its products.',
	noMatchTitle: 'No product matches',
	noMatchText: 'Try other words or choose another category.',
	clearFilters: 'Show all products',

	colName: 'Category name',
	colAttributes: 'Properties',
	attributes: (n: string) => `${n} properties`,
	noAttributes: 'No properties',
	categoriesEmptyTitle: 'You have made no category yet',
	categoriesEmptyText: 'For example "Phone cases" or "Chargers". You put the products in these categories later.',

	colWho: 'Name',
	colProduct: 'Product',
	colMessage: 'Message',
	colStatus: 'Status',
	colChanged: 'Last changed',
	colActions: 'Actions',
	openRequest: (name: string) => `Open the request from "${name}"`,
	editCategory: (name: string) => `Edit "${name}"`,
	requestsEmptyTitle: 'No request has arrived yet',
	requestsEmptyText: "When a visitor fills in a product's purchase form, the request appears here.",

	newTitle: { shop_product: 'New product', shop_category: 'New category', shop_request: 'New purchase request' } as Record<string, string>,
	back: (plural: string) => `Back to ${plural}`,
	notFound: 'This item was not found.'
};
