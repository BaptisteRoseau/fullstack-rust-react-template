# payments_payment.refund_status

The refund status with details.

```jsonc
{
  "status": "CANCELLED",  // string, optional, enum: "CANCELLED", "FAILED", "PENDING", "COMPLETED", The status of the refund.
  "status_details": {
    "reason": "ECHECK"  // string, optional, enum: "ECHECK", The reason why the refund has the `PENDING` or `FAILED` status.
  }
}
```
