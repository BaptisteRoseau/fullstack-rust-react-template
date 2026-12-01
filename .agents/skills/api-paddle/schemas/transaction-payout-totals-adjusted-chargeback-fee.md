# TransactionPayoutTotalsAdjustedChargebackFee

Details of any chargeback fees incurred for this transaction.

```jsonc
{
  "amount": "string",  // string, required, Chargeback fee converted into the payout currency.
  "original": null  // any, required, Chargeback fee before conversion to the payout currency. `null` when the chargeback fee is the same as the payout currency.
}
```
