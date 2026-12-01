# AdjustmentStatus

Status of this adjustment. Set automatically by Paddle.

Most refunds for live accounts are created with the status of `pending_approval`
until reviewed by Paddle, but some are automatically approved. For sandbox
accounts, Paddle automatically approves refunds every ten minutes.

Credit adjustments don't require approval from Paddle, so they're created as
`approved`.

```jsonc
"pending_approval"  // string, enum: "pending_approval", "approved", "rejected", "reversed", Status of this adjustment. Set automatically by Paddle.  Most refunds for live accounts are created with the status of `pending_approval` until reviewed by Paddle, but some are automatically approved. For sandbox accounts, Paddle automatically approves refunds every ten minutes.  Credit adjustments don't require approval from Paddle, so they're created as `approved`.
```
