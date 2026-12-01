# venmo_wallet_experience_context

Customizes the buyer experience during the approval process for payment with
Venmo.**Note:** Partners and Marketplaces might configure `shipping_preference`
during partner account setup, which overrides the request values.

```jsonc
{
  "brand_name": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^.*$", The business name of the merchant. The pattern is defined by an external party and supports Unicode.
  "shipping_preference": "GET_FROM_FILE",  // string, optional, enum: "GET_FROM_FILE", "NO_SHIPPING", "SET_PROVIDED_ADDRESS", The location from which the shipping address is derived.
  "order_update_callback_config": {
    "callback_events": [  // array of string, required
      "SHIPPING_ADDRESS"
    ],
    "callback_url": "string"  // string, format: uri, required, minLength: 10, maxLength: 2040, Merchant provided CallBack url.PayPal/Venmo will use this url to call the merchant back when the events occur .PayPal/Venmo expects a secured url usually in the https format.merchant can append the cart id or other params part of the url as query or path params.
  },
  "user_action": "CONTINUE"  // string, optional, enum: "CONTINUE", "PAY_NOW", Configures a <strong>Continue</strong> or <strong>Pay Now</strong> checkout flow.
}
```
