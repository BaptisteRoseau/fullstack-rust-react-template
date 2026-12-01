# billing_subscriptions.taxes

The tax details.

```jsonc
{
  "percentage": "string",  // string, format: ppaas_common_percentage_v2, required, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The percentage, as a fixed-point, signed decimal number. For example, define a 19.99% interest rate as `19.99`.
  "inclusive": true  // boolean, optional, Indicates whether the tax was already included in the billing amount.
}
```
