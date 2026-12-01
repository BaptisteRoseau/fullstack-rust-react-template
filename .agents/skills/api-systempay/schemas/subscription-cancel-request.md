# SubscriptionCancelRequest

cancel an existing subscription

```jsonc
{
  "subscriptionId": "string",  // string, required, maxLength: 64, subscription reference defined by the merchant
  "paymentMethodToken": "string",  // string, required, minLength: 1, maxLength: 50, previously captured payment method token
  "terminationDate": "string"  // string, format: date-time, optional, minLength: 25, maxLength: 25, When the subscription terminates
}
```
