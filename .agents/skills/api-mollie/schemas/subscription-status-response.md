# subscription-status-response

The subscription's current status is directly related to the status of the
underlying customer or mandate that is enabling the subscription.

## Extensions

| Extension | Value |
| --- | --- |
| `speakeasy-unknown-values` | `allow` |

```jsonc
"active"  // string, enum: "pending", "active", "canceled", "suspended", "completed", The subscription's current status is directly related to the status of the underlying customer or mandate that is enabling the subscription.
```
