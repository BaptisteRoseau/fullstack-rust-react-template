# AdjustmentItem

```jsonc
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
```
