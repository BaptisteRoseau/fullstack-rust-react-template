# SubscriptionUpdateItem

```jsonc
{
  "price_id": "string",  // string, required, Paddle ID for the price to add to this subscription, prefixed with `pri_`.
  "quantity": 0.0  // number, optional, min: 1, Quantity of this item to add to the subscription. If updating an existing item and not changing the quantity, you may omit `quantity`.
}
```
