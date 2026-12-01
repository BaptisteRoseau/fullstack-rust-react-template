# cancelUrl

The URL your customer will be redirected to when the customer explicitly cancels
the payment. If this URL is not provided, the customer will be redirected to the
`redirectUrl` instead — see above.

Mollie will always give you status updates via webhooks, including for the
canceled status. This parameter is therefore entirely optional, but can be
useful when implementing a dedicated customer-facing flow to handle payment
cancellations.

```jsonc
"https://example.org/cancel"  // array[string, null], The URL your customer will be redirected to when the customer explicitly cancels the payment. If this URL is not provided, the customer will be redirected to the `redirectUrl` instead — see above.  Mollie will always give you status updates via webhooks, including for the canceled status. This parameter is therefore entirely optional, but can be useful when implementing a dedicated customer-facing flow to handle payment cancellations.
```
