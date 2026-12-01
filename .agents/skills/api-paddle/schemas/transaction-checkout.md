# TransactionCheckout

Paddle Checkout details for this transaction. Returned for
automatically-collected transactions and where `billing_details.enable_checkout`
is `true` for manually-collected transactions; `null` otherwise.

```jsonc
{
  "url": null  // any, required, minLength: 1, maxLength: 2048, Paddle Checkout URL for this transaction, composed of the URL passed in the request or your default payment URL + `?_ptxn=` and the Paddle ID for this transaction.
}
```
