# AdjustmentPayoutTotals

Breakdown of how this adjustment affects your payout balance.

```jsonc
{
  "subtotal": "string",  // string, required, Adjustment total before tax and fees.
  "tax": "string",  // string, required, Total tax on the adjustment subtotal.
  "total": "string",  // string, required, Adjustment total after tax.
  "fee": "string",  // string, required, Adjusted Paddle fee.
  "retained_fee": "string",  // string, required, Paddle fees retained for this adjustment.
  "chargeback_fee": {
    "amount": "string",  // string, required, Chargeback fee converted into the payout currency.
    "original": null  // any, required, Chargeback fee before conversion to the payout currency. `null` when the chargeback fee is the same as the payout currency.
  },
  "earnings": "string",  // string, required, Adjusted payout earnings. This is the adjustment total plus adjusted fees.
  "currency_code": "string"  // string, required, Three-letter ISO 4217 currency code used for the payout for this transaction. If your primary currency has changed, this reflects the primary currency at the time the transaction was billed.
}
```
