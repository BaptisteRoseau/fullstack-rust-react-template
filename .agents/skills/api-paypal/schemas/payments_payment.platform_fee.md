# payments_payment.platform_fee

The platform or partner fee, commission, or brokerage fee that is associated
with the transaction. Not a separate or isolated transaction leg from the
external perspective. The platform fee is limited in scope and is always
associated with the original payment for the purchase unit.

```jsonc
{
  "amount": {
    "currency_code": "string",  // string, required, minLength: 3, maxLength: 3, pattern: "^[\S\s]*$", The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
    "value": "string"  // string, required, minLength: 0, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
  },
  "payee": {
    "email_address": "string",  // string, optional
    "merchant_id": "string"  // string, optional
  }
}
```
