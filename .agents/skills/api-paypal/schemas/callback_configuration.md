# callback_configuration

CallBack Configuration that the merchant can provide to PayPal/Venmo.

```jsonc
{
  "callback_events": [  // array of string, required
    "SHIPPING_ADDRESS"
  ],
  "callback_url": "string"  // string, format: uri, required, minLength: 10, maxLength: 2040, Merchant provided CallBack url.PayPal/Venmo will use this url to call the merchant back when the events occur .PayPal/Venmo expects a secured url usually in the https format.merchant can append the cart id or other params part of the url as query or path params.
}
```
