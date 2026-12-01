# p24_request

Information needed to pay using P24 (Przelewy24).

```jsonc
{
  "name": "string",  // string, required
  "email": "string",  // string, required
  "country_code": "string",  // string, required
  "experience_context": {
    "brand_name": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^.*$", The label that overrides the business name in the PayPal account on the PayPal site. The pattern is defined by an external party and supports Unicode.
    "locale": "string",  // string, optional
    "shipping_preference": "GET_FROM_FILE",  // string, optional, enum: "GET_FROM_FILE", "NO_SHIPPING", "SET_PROVIDED_ADDRESS", The location from which the shipping address is derived.
    "return_url": "string",  // string, optional
    "cancel_url": "string"  // string, optional
  }
}
```
