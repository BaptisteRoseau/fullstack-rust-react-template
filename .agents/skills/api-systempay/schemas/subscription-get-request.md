# SubscriptionGetRequest

retrieve an existing subscription

```jsonc
{
  "subscriptionId": "string",  // string, required, maxLength: 64, subscription reference defined by the merchant
  "paymentMethodToken": "string"  // string, required, minLength: 1, maxLength: 50, previously captured payment method token
}
```
