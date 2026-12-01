# AdjustmentTotals

Breakdown of the total for an adjustment.

```jsonc
{
  "subtotal": "string",  // string, required, Total before tax. For tax adjustments, the value is 0.
  "tax": "string",  // string, required, Total tax on the subtotal.
  "total": "string",  // string, required, Total after tax.
  "fee": "string",  // string, required, Total fee taken by Paddle for this adjustment.
  "retained_fee": "string",  // string, optional, Paddle fees retained for this adjustment.
  "earnings": "string",  // string, required, Total earnings. This is the subtotal minus the fee. For tax adjustments, this value is negative, which means a positive effect in the transaction earnings. This is because the fee is originally calculated from the transaction total, so if a tax adjustment is made, then the fee portion of it is returned.
  "currency_code": "string"  // string, required, Three-letter ISO 4217 currency code used for this adjustment.
}
```
