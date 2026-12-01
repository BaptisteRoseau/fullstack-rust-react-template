# TransactionItemCreateWithPriceId

Add a catalog item to a transaction. In this case, the product and price that
you're billing for exist in your product catalog in Paddle.

```jsonc
{
  "quantity": 0,  // integer, required, min: 1, Quantity of this item on the transaction.
  "proration": null,  // any, optional, How proration was calculated for this item. Populated when a transaction is created from a subscription change, where `proration_billing_mode` was `prorated_immediately` or `prorated_next_billing_period`. Set automatically by Paddle.
  "price_id": "string"  // string, required, Paddle ID of an existing catalog price to add to this transaction, prefixed with `pri_`.
}
```
