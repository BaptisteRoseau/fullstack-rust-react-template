# webhookUrl

The webhook URL where we will send payment status updates to.

The webhookUrl is optional, but without a webhook you will miss out on important
status changes to your payment.

The webhookUrl must be reachable from Mollie's point of view, so you cannot use
`localhost`. If you want to use webhook during development on `localhost`, you
must use a tool like ngrok to have the webhooks delivered to your local machine.

```jsonc
"https://example.org/webhooks"  // array[string, null], The webhook URL where we will send payment status updates to.  The webhookUrl is optional, but without a webhook you will miss out on important status changes to your payment.  The webhookUrl must be reachable from Mollie's point of view, so you cannot use `localhost`. If you want to use webhook during development on `localhost`, you must use a tool like ngrok to have the webhooks delivered to your local machine.
```
