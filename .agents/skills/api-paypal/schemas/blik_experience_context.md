# blik_experience_context

Customizes the payer experience during the approval process for the BLIK
payment.

```jsonc
{
  "brand_name": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^.*$", The label that overrides the business name in the PayPal account on the PayPal site. The pattern is defined by an external party and supports Unicode.
  "locale": "string",  // string, optional
  "shipping_preference": "GET_FROM_FILE",  // string, optional, enum: "GET_FROM_FILE", "NO_SHIPPING", "SET_PROVIDED_ADDRESS", The location from which the shipping address is derived.
  "return_url": "string",  // string, optional
  "cancel_url": "string",  // string, optional
  "consumer_ip": "string",  // string, optional
  "consumer_user_agent": "string"  // string, optional, minLength: 1, maxLength: 256, pattern: "^.*$", The payer's User Agent. For example, Mozilla/5.0 (Macintosh; Intel Mac OS X x.y; rv:42.0).
}
```
