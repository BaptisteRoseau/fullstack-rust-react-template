# TransactionCheckoutCreate

Paddle Checkout details for this transaction. You may pass a URL when creating
or updating an automatically-collected transaction, or when creating or updating
a manually-collected transaction where `billing_details.enable_checkout` is
`true`.

```jsonc
{
  "url": null  // any, optional, minLength: 1, maxLength: 2048, Checkout URL to use for the payment link for this transaction. Pass the URL for an approved domain, or `null` to set to your default payment URL.  Paddle returns a unique payment link composed of the URL passed or your default payment URL + `?_ptxn=` and the Paddle ID for this transaction.
}
```
