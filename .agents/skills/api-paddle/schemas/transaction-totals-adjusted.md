# TransactionTotalsAdjusted

Breakdown of the totals for a transaction after adjustments.

```jsonc
{
  "subtotal": "string",  // string, required, Subtotal before discount, tax, and deductions. If an item, unit price multiplied by quantity.
  "tax": "string",  // string, required, Total tax on the subtotal.
  "total": "string",  // string, required, Total after tax.
  "grand_total": "string",  // string, required, Total due after credits but before any payments.
  "grand_total_tax": "string",  // string, required, Net tax amount included in `grand_total`. Equals the full `tax` amount unless credits are applied, in which case this value is proportionally reduced.
  "fee": null,  // any, required, Total fee taken by Paddle for this transaction. `null` until the transaction is `completed` and the fee is processed.
  "retained_fee": "string",  // string, required, Total Paddle fees retained for this adjustment.
  "earnings": null,  // any, required, Total earnings for this transaction. This is the total minus the fee. `null` until the transaction is `completed` and the fee is processed.
  "currency_code": "string"  // string, required, Three-letter ISO 4217 currency code of the currency used for this transaction.
}
```
