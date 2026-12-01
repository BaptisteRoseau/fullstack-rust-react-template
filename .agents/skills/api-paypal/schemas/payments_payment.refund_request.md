# payments_payment.refund_request

Refunds a captured payment, by ID. For a full refund, include an empty request
body. For a partial refund, include an `amount` object in the request body.

```jsonc
{
  "amount": {
    "currency_code": "string",  // string, required, minLength: 3, maxLength: 3, pattern: "^[\S\s]*$", The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
    "value": "string"  // string, required, minLength: 0, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
  },
  "custom_id": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^.*$", The API caller-provided external ID. Used to reconcile API caller-initiated transactions with PayPal transactions. Appears in transaction and settlement reports. The pattern is defined by an external party and supports Unicode.
  "invoice_id": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^.*$", The API caller-provided external invoice ID for this order. The pattern is defined by an external party and supports Unicode.
  "note_to_payer": "string",  // string, optional, minLength: 1, maxLength: 255, pattern: "^.*$", The reason for the refund. Appears in both the payer's transaction history and the emails that the payer receives. The pattern is defined by an external party and supports Unicode.
  "payment_instruction": {
    "platform_fees": [  // array of object, optional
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
    ]
  }
}
```
