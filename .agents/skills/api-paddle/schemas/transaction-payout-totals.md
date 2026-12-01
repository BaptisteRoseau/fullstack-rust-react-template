# TransactionPayoutTotals

Breakdown of the payout total for a transaction. `null` until the transaction is
`completed`. Returned in your payout currency.

```jsonc
{
  "subtotal": "string",  // string, required, Total before tax and fees.
  "discount": "string",  // string, required, Total discount as a result of any discounts applied. Except for percentage discounts, Paddle applies tax to discounts based on the line item `price.tax_mode`. If `price.tax_mode` for a line item is `internal`, Paddle removes tax from the discount applied.
  "tax": "string",  // string, required, Total tax on the subtotal.
  "total": "string",  // string, required, Total after tax.
  "credit": "string",  // string, required, Total credit applied to this transaction. This includes credits applied using a customer's credit balance and adjustments to a `billed` transaction.
  "credit_to_balance": "string",  // string, required, Additional credit generated from negative `details.line_items`. This credit is added to the customer balance.
  "balance": "string",  // string, required, Total due on a transaction after credits and any payments.
  "grand_total": "string",  // string, required, Total due on a transaction after credits but before any payments.
  "grand_total_tax": "string",  // string, required, Net tax amount included in `grand_total`. Equals the full `tax` amount unless credits are applied, in which case this value is proportionally reduced.
  "fee": "string",  // string, required, Total fee taken by Paddle for this payout.
  "earnings": "string",  // string, required, Total earnings for this payout. This is the subtotal minus the Paddle fee.
  "currency_code": "string",  // string, required, Three-letter ISO 4217 currency code used for the payout for this transaction. If your primary currency has changed, this reflects the primary currency at the time the transaction was billed.
  "exchange_rate": "1",  // string, required
  "fee_rate": "string"  // string, required, Paddle fee rate that was applied to this transaction.
}
```
