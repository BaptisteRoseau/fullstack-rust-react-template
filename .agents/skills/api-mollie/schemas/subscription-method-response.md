# subscription-method-response

The payment method used for this subscription. If omitted, any of the customer's
valid mandates may be used.

## Extensions

| Extension | Value |
| --- | --- |
| `speakeasy-unknown-values` | `allow` |

```jsonc
"paypal"  // array[string, null], enum: "creditcard", "directdebit", "paypal", null, The payment method used for this subscription. If omitted, any of the customer's valid mandates may be used.
```
