# SubscriptionUpdateDiscount

Details of the discount applied to this subscription. Include to add a discount
to a subscription. `null` to remove a discount.

```jsonc
{
  "id": "string",  // string, required, pattern: "^dsc_[a-z\d]{26}$", Unique Paddle ID for this discount, prefixed with `dsc_`.
  "effective_from": "string"  // string, required, When this discount should take effect from.
}
```
