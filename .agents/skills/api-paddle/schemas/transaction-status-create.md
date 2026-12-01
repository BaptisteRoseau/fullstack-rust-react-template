# TransactionStatusCreate

Status of this transaction. You may set a transaction to `billed` or `canceled`,
other statuses are set automatically by Paddle. Automatically-collected
transactions may return `completed` if payment is captured successfully, or
`past_due` if payment failed.

```jsonc
"draft"  // string, enum: "draft", "ready", "billed", "paid", "completed", "canceled", "past_due", Status of this transaction. You may set a transaction to `billed` or `canceled`, other statuses are set automatically by Paddle. Automatically-collected transactions may return `completed` if payment is captured successfully, or `past_due` if payment failed.
```
