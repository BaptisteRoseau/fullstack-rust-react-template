# TransactionItemId

Unique Paddle ID for this transaction item, prefixed with `txnitm_`. Used when
working with
[adjustments](https://developer.paddle.com/build/transactions/create-transaction-adjustments).

```jsonc
"string"  // string, pattern: "^txnitm_[a-z\d]{26}$", Unique Paddle ID for this transaction item, prefixed with `txnitm_`. Used when working with [adjustments](https://developer.paddle.com/build/transactions/create-transaction-adjustments).
```
