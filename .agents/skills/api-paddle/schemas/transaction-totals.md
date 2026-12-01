# TransactionTotals

Breakdown of the total for a transaction. These numbers can be negative when
dealing with subscription updates that result in credit.

```jsonc
{
  "subtotal": "string",  // string, required, Subtotal before discount, tax, and deductions. If an item, unit price multiplied by quantity.
  "discount": "string",  // string, required, Total discount as a result of any discounts applied.  Except for percentage discounts, Paddle applies tax to discounts based on the line item `price.tax_mode`. If `price.tax_mode` for a line item is `internal`, Paddle removes tax from the discount applied.
  "tax": "string",  // string, required, Total tax on the subtotal.
  "total": "string",  // string, required, Total after discount and tax.
  "credit": "string",  // string, required, Total credit applied to this transaction. This includes credits applied using a customer's credit balance and adjustments to a `billed` transaction.
  "credit_to_balance": "string",  // string, required, Additional credit generated from negative `details.line_items`. This credit is added to the customer balance.
  "balance": "string",  // string, required, Total due on a transaction after credits and any payments.
  "grand_total": "string",  // string, required, Total due on a transaction after credits but before any payments.
  "grand_total_tax": "string",  // string, required, Net tax amount included in `grand_total`. Equals the full `tax` amount unless credits are applied, in which case this value is proportionally reduced.
  "fee": null,  // any, required, Total fee taken by Paddle for this transaction. `null` until the transaction is `completed` and the fee is processed.
  "earnings": null,  // any, required, Total earnings for this transaction. This is the total minus the Paddle fee. `null` until the transaction is `completed` and the fee is processed.
  "currency_code": "string"  // string, required, Three-letter ISO 4217 currency code of the currency used for this transaction.
}
```
