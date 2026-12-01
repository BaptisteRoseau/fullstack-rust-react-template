# cobranded_card

Details about the merchant cobranded card used for order purchase.

```jsonc
{
  "labels": [  // array of string, optional
    "string"
  ],
  "payee": {
    "email_address": "string",  // string, optional
    "merchant_id": "string"  // string, optional
  },
  "amount": {
    "currency_code": "string",  // string, required, minLength: 3, maxLength: 3, pattern: "^[\S\s]*$", The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
    "value": "string"  // string, required, minLength: 0, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
  }
}
```
