# redirectUrl

The URL your customer will be redirected to after the payment process.

It could make sense for the redirectUrl to contain a unique identifier – like
your order ID – so you can show the right page referencing the order when your
customer returns.

The parameter is normally required, but can be omitted for recurring payments
(`sequenceType: recurring`) and for Apple Pay payments with an
`applePayPaymentToken`.

```jsonc
"https://example.org/redirect"  // array[string, null], The URL your customer will be redirected to after the payment process.  It could make sense for the redirectUrl to contain a unique identifier – like your order ID – so you can show the right page referencing the order when your customer returns.  The parameter is normally required, but can be omitted for recurring payments (`sequenceType: recurring`) and for Apple Pay payments with an `applePayPaymentToken`.
```
