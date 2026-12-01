# mandate-status-response

The status of the mandate. A status can be `pending` for mandates when the first
payment is not yet finalized, or when we did not received the IBAN yet from the
first payment.

## Extensions

| Extension | Value |
| --- | --- |
| `speakeasy-unknown-values` | `allow` |

```jsonc
"valid"  // string, enum: "valid", "pending", "invalid", The status of the mandate. A status can be `pending` for mandates when the first payment is not yet finalized, or when we did not received the IBAN yet from the first payment.
```
