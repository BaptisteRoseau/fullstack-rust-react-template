# billing_subscriptions.plan_override

An inline plan object to customise the subscription. You can override plan level
default attributes by providing customised values for the subscription in this
object.

```jsonc
{
  "billing_cycles": [  // array of billing_subscriptions.billing_cycle_override, optional
    {
      "pricing_scheme": {
        "version": 0,  // integer, optional, min: 0, max: 999, The version of the pricing scheme.
        "fixed_price": {
          "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
          "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
        },
        "pricing_model": "VOLUME",  // string, optional, minLength: 1, maxLength: 24, pattern: "^[A-Z_]+$", enum: "VOLUME", "TIERED", The pricing model for tiered plan. The `tiers` parameter is required.
        "tiers": [  // array of billing_subscriptions.pricing_tier, optional
          {
            "starting_quantity": "string",  // string, required, minLength: 1, maxLength: 32, pattern: "^([0-9]+|([0-9]+)?[.][0-9]+)$", The starting quantity for the tier.
            "ending_quantity": "string",  // string, optional, minLength: 1, maxLength: 32, pattern: "^([0-9]+|([0-9]+)?[.][0-9]+)$", The ending quantity for the tier. Optional for the last tier.
            "amount": {
              "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
              "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
            }
          }
        ],
        "create_time": "string",  // string, format: ppaas_date_time_v3, optional, minLength: 20, maxLength: 64, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])[T,t]([0-1][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)([.][0-9]+)?([Zz]|[+-][0-9]{2}:[0-9]{2})$", The date and time, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required while fractional seconds are optional.<blockquote><strong>Note:</strong> The regular expression provides guidance but does not reject all invalid dates.</blockquote>
        "update_time": "string"  // string, format: ppaas_date_time_v3, optional, minLength: 20, maxLength: 64, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])[T,t]([0-1][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)([.][0-9]+)?([Zz]|[+-][0-9]{2}:[0-9]{2})$", The date and time, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required while fractional seconds are optional.<blockquote><strong>Note:</strong> The regular expression provides guidance but does not reject all invalid dates.</blockquote>
      },
      "sequence": 0,  // integer, required, min: 1, max: 99, The order in which this cycle is to run among other billing cycles. For example, a trial billing cycle has a `sequence` of `1` while a regular billing cycle has a `sequence` of `2`, so that trial cycle runs before the regular cycle.
      "total_cycles": 0  // integer, optional, min: 0, max: 999, The number of times this billing cycle gets executed. Trial billing cycles can only be executed a finite number of times (value between <code>1</code> and <code>999</code> for <code>total_cycles</code>). Regular billing cycles can be executed infinite times (value of <code>0</code> for <code>total_cycles</code>) or a finite number of times (value between <code>1</code> and <code>999</code> for <code>total_cycles</code>).
    }
  ],
  "payment_preferences": {
    "auto_bill_outstanding": false,  // boolean, optional, Indicates whether to automatically bill the outstanding amount in the next billing cycle.
    "setup_fee": {
      "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
      "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
    },
    "setup_fee_failure_action": "CONTINUE",  // string, optional, minLength: 1, maxLength: 24, pattern: "^[A-Z_]+$", enum: "CONTINUE", "CANCEL", The action to take on the subscription if the initial payment for the setup fails.
    "payment_failure_threshold": 0  // integer, optional, min: 0, max: 999, The maximum number of payment failures before a subscription is suspended. For example, if `payment_failure_threshold` is `2`, the subscription automatically updates to the `SUSPEND` state if two consecutive payments fail.
  },
  "taxes": {
    "percentage": "string",  // string, format: ppaas_common_percentage_v2, optional, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The percentage, as a fixed-point, signed decimal number. For example, define a 19.99% interest rate as `19.99`.
    "inclusive": false  // boolean, optional, Indicates whether the tax was already included in the billing amount.
  }
}
```
