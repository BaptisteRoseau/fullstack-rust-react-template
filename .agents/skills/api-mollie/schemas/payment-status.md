# payment-status

The payment's status. Refer to the [documentation regarding
statuses](https://docs.mollie.com/docs/handling-payment-status) for more info
about which statuses occur at what point.

## Extensions

| Extension | Value |
| --- | --- |
| `speakeasy-unknown-values` | `allow` |

```jsonc
"open"  // string, enum: "open", "pending", "authorized", "paid", "canceled", "expired", "failed", The payment's status. Refer to the [documentation regarding statuses](https://docs.mollie.com/docs/handling-payment-status) for more info about which statuses occur at what point.
```
