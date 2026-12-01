# AdjustmentPreview

Represents an adjustment entity when previewing adjustments.

```jsonc
{
  "transaction_id": "string",  // string, required, Paddle ID for this transaction entity that this adjustment relates to, prefixed with `txn_`.
  "items": [  // array of AdjustmentItem, required
    {
      "item_id": "string",  // string, required, Paddle ID for the transaction item that this adjustment item relates to, prefixed with `txnitm_`.
      "type": "string",  // string, required, Type of adjustment for this transaction item. `tax` adjustments are automatically created by Paddle. Include `amount` when creating a `partial` adjustment.
      "amount": null,  // any, required, Amount adjusted for this transaction item. Required when item `type` is `partial`.
      "proration": null,  // any, required, How proration was calculated for this adjustment item.
      "totals": {
        "subtotal": "string",  // string, required, Amount multiplied by quantity.
        "tax": "string",  // string, required, Total tax on the subtotal.
        "total": "string"  // string, required, Total after tax.
      }
    }
  ],
  "totals": {
    "subtotal": "string",  // string, required, Total before tax. For tax adjustments, the value is 0.
    "tax": "string",  // string, required, Total tax on the subtotal.
    "total": "string",  // string, required, Total after tax.
    "fee": "string",  // string, required, Total fee taken by Paddle for this adjustment.
    "retained_fee": "string",  // string, optional, Paddle fees retained for this adjustment.
    "earnings": "string",  // string, required, Total earnings. This is the subtotal minus the fee. For tax adjustments, this value is negative, which means a positive effect in the transaction earnings. This is because the fee is originally calculated from the transaction total, so if a tax adjustment is made, then the fee portion of it is returned.
    "currency_code": "string"  // string, required, Three-letter ISO 4217 currency code used for this adjustment.
  }
}
```
