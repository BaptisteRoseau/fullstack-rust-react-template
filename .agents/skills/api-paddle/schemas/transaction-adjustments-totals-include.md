# TransactionAdjustmentsTotalsInclude

Breakdown of all the adjustments made against a transaction in the transaction
currency.

```jsonc
{
  "subtotal": "string",  // string, required, Total before tax.
  "tax": "string",  // string, required, Total tax on the subtotal.
  "total": "string",  // string, required, Total after tax.
  "fee": "string",  // string, required, Total fee taken by Paddle.
  "retained_fee": "string",  // string, required, Total gateway fee retained by Paddle.
  "earnings": "string",  // string, required, Total earnings. This is the subtotal minus the fee. For tax adjustments, this value is negative, which means a positive effect in the transaction earnings. This is because the fee is originally calculated from the transaction total, so if a tax adjustment is made, then the fee portion of it is returned. As a result, the earnings from all the adjustments performed could be either negative, positive or zero.
  "breakdown": {
    "credit": "string",  // string, required, Total amount of credit adjustments.
    "refund": "string",  // string, required, Total amount of refund adjustments.
    "chargeback": "string"  // string, required, Total amount of chargeback adjustments.
  },
  "currency_code": "string"  // string, required, Three-letter ISO 4217 currency code used for adjustments for this transaction.
}
```
