# TransactionPayoutTotalsAdjusted

Breakdown of the payout total for a transaction after adjustments. `null` until
the transaction is `completed`.

```jsonc
{
  "subtotal": "string",  // string, required, Total before tax and fees.
  "tax": "string",  // string, required, Total tax on the subtotal.
  "total": "string",  // string, required, Total after tax.
  "fee": "string",  // string, required, Total fee taken by Paddle for this payout.
  "retained_fee": "string",  // string, required, Paddle fees retained for this adjustment.
  "chargeback_fee": {
    "amount": "string",  // string, required, Chargeback fee converted into the payout currency.
    "original": null  // any, required, Chargeback fee before conversion to the payout currency. `null` when the chargeback fee is the same as the payout currency.
  },
  "earnings": "string",  // string, required, Total earnings for this payout. This is the subtotal minus the fee.
  "currency_code": "string",  // string, required, Three-letter ISO 4217 currency code used for the payout for this transaction. If your primary currency has changed, this reflects the primary currency at the time the transaction was billed.
  "exchange_rate": "string"  // string, required, Currency exchange rate, including margin if applicable. `1.0` if the transaction currency matches your payout currency.
}
```
