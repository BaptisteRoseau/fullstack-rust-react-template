# mobile_web_context

Buyer's mobile web browser context to app switch to the PayPal consumer app.

```jsonc
{
  "return_flow": "AUTO",  // string, optional, enum: "AUTO", "MANUAL", Merchant preference on how the buyer can navigate back to merchant website post approving the transaction on the PayPal App.
  "buyer_user_agent": "string"  // string, optional, minLength: 1, maxLength: 512, pattern: "^.*$", User agent from the request originating from the buyer's device. This will be used to identify the buyer's operating system and browser versions. NOTE: Merchants must not alter or modify the buyer's device user agent.
}
```
