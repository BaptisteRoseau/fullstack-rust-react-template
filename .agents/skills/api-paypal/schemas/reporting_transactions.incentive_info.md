# reporting_transactions.incentive_info

The incentive details.

```jsonc
{
  "incentive_details": [  // array of reporting_transactions.incentive_detail, optional
    {
      "incentive_type": "string",  // string, optional, minLength: 1, maxLength: 500, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The type of incentive, such as a special offer or coupon.
      "incentive_code": "string",  // string, optional, minLength: 1, maxLength: 200, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The code that identifies an incentive, such as a coupon.
      "incentive_amount": {
        "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
        "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
      },
      "incentive_program_code": "string"  // string, optional, minLength: 1, maxLength: 100, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The incentive program code that identifies a merchant loyalty or incentive program.
    }
  ]
}
```
