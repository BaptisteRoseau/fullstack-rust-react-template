# TransactionPayoutTotalsAdjustedChargebackFeeOriginal

Chargeback fee before conversion to the payout currency. `null` when the
chargeback fee is the same as the payout currency.

```jsonc
{
  "amount": "string",  // string, required, Fee amount for this chargeback in the original currency.
  "currency_code": "string"  // string, required, Three-letter ISO 4217 currency code for the original chargeback fee.
}
```
