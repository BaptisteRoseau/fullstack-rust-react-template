# mandate-status

The status of the mandate. A status can be `pending` for mandates when the first
payment is not yet finalized, or when we did not received the IBAN yet from the
first payment.

```jsonc
"valid"  // string, enum: "valid", "pending", "invalid", The status of the mandate. A status can be `pending` for mandates when the first payment is not yet finalized, or when we did not received the IBAN yet from the first payment.
```
