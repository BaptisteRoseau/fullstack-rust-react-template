# SubscriptionUpdateProrationBillingMode

How Paddle should handle proration calculation for changes made to a
subscription or its items. Required when making changes that impact billing.

For automatically-collected subscriptions, responses may take longer than usual
if a proration billing mode that collects for payment immediately is used.

```jsonc
"prorated_immediately"  // string, enum: "prorated_immediately", "prorated_next_billing_period", "full_immediately", "full_next_billing_period", "do_not_bill", How Paddle should handle proration calculation for changes made to a subscription or its items. Required when making changes that impact billing.  For automatically-collected subscriptions, responses may take longer than usual if a proration billing mode that collects for payment immediately is used.
```
