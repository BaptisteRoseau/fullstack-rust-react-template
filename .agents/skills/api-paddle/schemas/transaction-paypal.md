# TransactionPaypal

PayPal payment attempt metadata

```jsonc
{
  "email": "string",  // string, required, Email address associated with the PayPal account.
  "reference": null  // any, required, PayPal billing agreement identifier. Only populated for subscription payments where a billing agreement was created between the customer and PayPal. `null` for one-off PayPal payments.
}
```
