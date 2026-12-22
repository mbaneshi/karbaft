-- Money in more than one currency (foreign adapter contracts, slice F1). A payment intent
-- records its currency. Every existing row and the wallet top-up path are rial, so the
-- default keeps them valid unchanged. `amount_rial` holds minor units of `currency`
-- (a later cleanup may rename the column once no rial-only code reads it).
ALTER TABLE payment_intent ADD COLUMN currency TEXT NOT NULL DEFAULT 'IRR'
    CHECK (currency IN ('IRR', 'AED', 'USD', 'EUR'));
