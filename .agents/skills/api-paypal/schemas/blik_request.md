# blik_request

Information needed to pay using BLIK.

```jsonc
{
  "name": "string",  // string, required
  "country_code": "string",  // string, required
  "email": "string",  // string, optional
  "experience_context": {
    "brand_name": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^.*$", The label that overrides the business name in the PayPal account on the PayPal site. The pattern is defined by an external party and supports Unicode.
    "locale": "string",  // string, optional
    "shipping_preference": "GET_FROM_FILE",  // string, optional, enum: "GET_FROM_FILE", "NO_SHIPPING", "SET_PROVIDED_ADDRESS", The location from which the shipping address is derived.
    "return_url": "string",  // string, optional
    "cancel_url": "string",  // string, optional
    "consumer_ip": "string",  // string, optional
    "consumer_user_agent": "string"  // string, optional, minLength: 1, maxLength: 256, pattern: "^.*$", The payer's User Agent. For example, Mozilla/5.0 (Macintosh; Intel Mac OS X x.y; rv:42.0).
  },
  "level_0": {
    "auth_code": "string"  // string, required, minLength: 6, maxLength: 6, pattern: "^[0-9]{6}$", The 6-digit code used to authenticate a consumer within BLIK.
  },
  "one_click": {
    "auth_code": "string",  // string, optional, minLength: 6, maxLength: 6, pattern: "^[0-9]{6}$", The 6-digit code used to authenticate a consumer within BLIK.
    "consumer_reference": "string",  // string, required, minLength: 3, maxLength: 64, pattern: "^[ -~]{3,64}$", The merchant generated, unique reference serving as a primary identifier for accounts connected between Blik and a merchant.
    "alias_label": "string",  // string, optional, minLength: 8, maxLength: 35, pattern: "^[ -~]{8,35}$", A bank defined identifier used as a display name to allow the payer to differentiate between multiple registered bank accounts.
    "alias_key": "string"  // string, optional, minLength: 1, maxLength: 19, pattern: "^[0-9]+$", A Blik-defined identifier for a specific Blik-enabled bank account that is associated with a given merchant. Used only in conjunction with a Consumer Reference.
  }
}
```
