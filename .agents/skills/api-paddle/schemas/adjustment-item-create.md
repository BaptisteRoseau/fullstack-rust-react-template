# AdjustmentItemCreate

```jsonc
{
  "item_id": "string",  // string, required, Paddle ID for the transaction item that this adjustment item relates to, prefixed with `txnitm_`.
  "type": "string",  // string, required, Type of adjustment for this transaction item. `tax` adjustments are automatically created by Paddle. Include `amount` when creating a `partial` adjustment.
  "amount": null  // any, optional, Amount adjusted for this transaction item. Required when item `type` is `partial`.
}
```
