# billing_subscriptions.taxes_override

The tax details.

```jsonc
{
  "percentage": "string",  // string, format: ppaas_common_percentage_v2, optional, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The percentage, as a fixed-point, signed decimal number. For example, define a 19.99% interest rate as `19.99`.
  "inclusive": false  // boolean, optional, Indicates whether the tax was already included in the billing amount.
}
```
