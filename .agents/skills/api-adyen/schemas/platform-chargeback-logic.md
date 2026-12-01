# PlatformChargebackLogic

```jsonc
{
  "behavior": "deductFromOneBalanceAccount",  // string, optional, enum: "deductFromOneBalanceAccount", "deductAccordingToSplitRatio", "deductFromLiableAccount", The method of handling the chargeback.  Possible values: **deductFromLiableAccount**, **deductFromOneBalanceAccount**, **deductAccordingToSplitRatio**.
  "costAllocationAccount": "string",  // string, optional, The unique identifier of the balance account to which the chargeback fees are booked. By default, the chargeback fees are booked to your liable balance account.
  "targetAccount": "string"  // string, optional, The unique identifier of the balance account against which the disputed amount is booked.  Required if `behavior` is **deductFromOneBalanceAccount**.
}
```
