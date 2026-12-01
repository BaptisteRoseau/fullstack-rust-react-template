# payment_instruction

Any additional payment instructions to be consider during payment processing.
This processing instruction is applicable for Capturing an order or Authorizing
an Order.

```jsonc
{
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
  ],
  "disbursement_mode": "string",  // string, optional
  "payee_pricing_tier_id": "string",  // string, optional, minLength: 1, maxLength: 20, pattern: "^.*$", This field is only enabled for selected merchants/partners to use and provides the ability to trigger a specific pricing rate/plan for a payment transaction. The list of eligible 'payee_pricing_tier_id' would be provided to you by your Account Manager. Specifying values other than the one provided to you by your account manager would result in an error.
  "payee_receivable_fx_rate_id": "string"  // string, optional, minLength: 1, maxLength: 4000, pattern: "^.*$", FX identifier generated returned by PayPal to be used for payment processing in order to honor FX rate (for eligible integrations) to be used when amount is settled/received into the payee account.
}
```
