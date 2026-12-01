# SubscriptionDiscount

Details of the discount applied to this subscription.

```jsonc
{
  "id": "string",  // string, required, pattern: "^dsc_[a-z\d]{26}$", Unique Paddle ID for this discount, prefixed with `dsc_`.
  "starts_at": null,  // any, required, RFC 3339 datetime string of when this discount was first applied. `null` for canceled subscriptions where a discount was redeemed but never applied to a transaction.
  "ends_at": null,  // any, required, RFC 3339 datetime string of when this discount no longer applies. Where a discount has `maximum_recurring_intervals`, this is the date of the last billing period where this discount applies. `null` where a discount recurs forever.
  "type": "recurring"  // string, required, enum: "recurring", "one-off", Whether this discount applies for multiple billing periods.
}
```
