# billing_subscriptions.pricing_tier_list

An array of pricing tiers which are used for billing volume/tiered plans.
pricing_model field has to be specified.

```jsonc
[
  {
    "starting_quantity": "string",  // string, required, minLength: 1, maxLength: 32, pattern: "^([0-9]+|([0-9]+)?[.][0-9]+)$", The starting quantity for the tier.
    "ending_quantity": "string",  // string, optional, minLength: 1, maxLength: 32, pattern: "^([0-9]+|([0-9]+)?[.][0-9]+)$", The ending quantity for the tier. Optional for the last tier.
    "amount": {
      "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
      "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
    }
  }
]
```
