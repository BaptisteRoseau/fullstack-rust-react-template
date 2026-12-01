# TransactionItemProration

How proration was calculated for this item. Populated when a transaction is
created from a subscription change, where `proration_billing_mode` was
`prorated_immediately` or `prorated_next_billing_period`. Set automatically by
Paddle.

```jsonc
{
  "rate": "string",  // string, required, Rate used to calculate proration.
  "billing_period": {
    "starts_at": "string",  // string, format: date-time, required, RFC 3339 datetime string of when this period starts.
    "ends_at": "string"  // string, format: date-time, required, RFC 3339 datetime string of when this period ends.
  }
}
```
