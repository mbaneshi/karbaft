# The tax of an order: half a page

Not advice on tax. Parts 2 and 3 are read from this repository at `dev`
86b9d4568. Parts 1 and 4 wait: the official pages do not open from where this
was written, and nothing here comes from memory or a blog.

## 1. Facts needed at the moment of sale

Not answered. To check in the documents: the day's rate; exempt or not; the
goods' or service's code; the unit; discount before or after tax; the buyer's
kind and number; rounding; the kind of invoice; which of these may be added later.

Documents needed, each in its newest official text with its date: the law of the
store terminals and the taxpayers' system (مودیان) with amendments; the VAT law
of 1400; the tax organisation's instruction for issuing the electronic invoice
with its annex of fields and patterns; the official text of this year's rate; the
rules of the goods and service code (شناسه کالا و خدمت).

## 2. What a shop order holds (`crates/modules/shop/src/order.rs`)

- A line: the product's address, name, price of one, quantity, line total.
- The order: items total, delivery name and price, total, currency (empty means
  rial), and the buyer's name, mobile and address, which retention later empties.
- Not on it: a tax rate or amount, exempt or not, a goods code (a product has the
  shop's own `code`, not copied to the line), a unit, a discount, a kind or
  number of the buyer, a kind of invoice.
- With or without tax: ADR 0609, decision 8: "The stored price is the price the
  buyer pays. No VAT field is added and none is computed; the VAT split belongs
  to the invoicing adapter, from a rate in the country profile, when an invoicing
  consumer exists." In the shop module no text about tax was found, so whoever
  types a price is not told.
- ADR 0009, point 6, says documents keep price, tax rate, name and address as
  at issue time. The order keeps price and name, no rate.

## 3. F's view: the official number belongs in an invoice record, not the order

It fits ADR 0011: a posted invoice is never edited and is reversed by a
counter-document. ADR 0011 is marked "not built yet", and its sentence that the
system requires gapless numbering is not checked here. One condition: a fact of
the sale that changes later (rate, exemption, code, unit) must be kept when the
sale is made, on the order or on a record made with it. An invoice made later
cannot read it back from the product. Which facts those are is part 1.

## 4. Before the first real sale, and what may wait

Not answered: it follows from part 1.

Portugal: its own documents and authority decide; none were read.
