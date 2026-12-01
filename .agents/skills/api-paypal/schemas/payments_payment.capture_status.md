# payments_payment.capture_status

The status and status details of a captured payment.

```jsonc
{
  "status": "COMPLETED",  // string, optional, enum: "COMPLETED", "DECLINED", "PARTIALLY_REFUNDED", "PENDING", "REFUNDED", "FAILED", The status of the captured payment.
  "status_details": {
    "reason": "BUYER_COMPLAINT"  // string, optional, enum: "BUYER_COMPLAINT", "CHARGEBACK", "ECHECK", "INTERNATIONAL_WITHDRAWAL", "OTHER", "PENDING_REVIEW", "RECEIVING_PREFERENCE_MANDATES_MANUAL_ACTION", "REFUNDED", "TRANSACTION_APPROVED_AWAITING_FUNDING", "UNILATERAL", "VERIFICATION_REQUIRED", "DECLINED_BY_RISK_FRAUD_FILTERS", The reason why the captured payment status is `PENDING` or `DENIED`.
  }
}
```
