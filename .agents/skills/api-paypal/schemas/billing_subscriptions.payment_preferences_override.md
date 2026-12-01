# billing_subscriptions.payment_preferences_override

The payment preferences to override at subscription level.

```jsonc
{
  "auto_bill_outstanding": false,  // boolean, optional, Indicates whether to automatically bill the outstanding amount in the next billing cycle.
  "setup_fee": {
    "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
    "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
  },
  "setup_fee_failure_action": "CONTINUE",  // string, optional, minLength: 1, maxLength: 24, pattern: "^[A-Z_]+$", enum: "CONTINUE", "CANCEL", The action to take on the subscription if the initial payment for the setup fails.
  "payment_failure_threshold": 0  // integer, optional, min: 0, max: 999, The maximum number of payment failures before a subscription is suspended. For example, if `payment_failure_threshold` is `2`, the subscription automatically updates to the `SUSPEND` state if two consecutive payments fail.
}
```
