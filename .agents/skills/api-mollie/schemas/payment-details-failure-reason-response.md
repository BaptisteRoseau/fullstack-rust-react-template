# payment-details-failure-reason-response

A failure code to help understand why the payment failed.

## Extensions

| Extension | Value |
| --- | --- |
| `speakeasy-unknown-values` | `allow` |

```jsonc
"card_declined"  // array[string, null], enum: "authentication_abandoned", "authentication_failed", "authentication_required", "authentication_unavailable_acs", "card_declined", "card_expired", "inactive_card", "insufficient_funds", "invalid_cvv", "invalid_card_holder_name", "invalid_card_number", "invalid_card_type", "possible_fraud", "refused_by_issuer", "unknown_reason", A failure code to help understand why the payment failed.
```
