# authorization_status

The status fields and status details for an authorized payment.

```jsonc
{
  "status": "CREATED",  // string, optional, enum: "CREATED", "CAPTURED", "DENIED", "PARTIALLY_CAPTURED", "VOIDED", "PENDING", The status for the authorized payment.
  "status_details": {
    "reason": "PENDING_REVIEW"  // string, optional, enum: "PENDING_REVIEW", "DECLINED_BY_RISK_FRAUD_FILTERS", The reason why the authorized status is `PENDING`.
  }
}
```
