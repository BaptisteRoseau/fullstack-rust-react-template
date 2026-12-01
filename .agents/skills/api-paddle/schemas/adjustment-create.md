# AdjustmentCreate

Represents an adjustment entity when creating adjustments.

```jsonc
{
  "action": "credit",  // string, required, enum: "credit", "refund", "chargeback", "chargeback_reverse", "chargeback_warning", "chargeback_warning_reverse", "credit_reverse", How this adjustment impacts the related transaction.
  "type": "partial",  // string, optional
  "tax_mode": "internal",  // string, optional
  "transaction_id": "string",  // string, required, Paddle ID of the transaction that this adjustment is for, prefixed with `txn_`.  Automatically-collected transactions must be `completed`; manually-collected transactions must have a status of `billed` or `past_due`  You can't create an adjustment for a transaction that has a refund that's pending approval.
  "reason": "string",  // string, required, pattern: ".*\S.*", Why this adjustment was created. Appears in the Paddle dashboard. Retained for recordkeeping purposes.
  "items": null  // any, optional, minItems: 1, maxItems: 100, List of transaction items to adjust. Required if `type` is not populated or set to `partial`.
}
```
