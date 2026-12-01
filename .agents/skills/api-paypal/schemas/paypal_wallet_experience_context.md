# paypal_wallet_experience_context

Customizes the payer experience during the approval process for payment with
PayPal.**Note:** Partners and Marketplaces might configure `brand_name` and
`shipping_preference` during partner account setup, which overrides the request
values.

```jsonc
{
  "brand_name": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^.*$", The label that overrides the business name in the PayPal account on the PayPal site. The pattern is defined by an external party and supports Unicode.
  "locale": "string",  // string, optional
  "shipping_preference": "GET_FROM_FILE",  // string, optional, enum: "GET_FROM_FILE", "NO_SHIPPING", "SET_PROVIDED_ADDRESS", The location from which the shipping address is derived.
  "contact_preference": "NO_CONTACT_INFO",  // string, optional, enum: "NO_CONTACT_INFO", "UPDATE_CONTACT_INFO", "RETAIN_CONTACT_INFO", The preference to display the contact information (buyer’s shipping email & phone number) on PayPal's checkout for easy merchant-buyer communication.
  "return_url": "string",  // string, optional
  "cancel_url": "string",  // string, optional
  "app_switch_context": {
    "native_app": {
      "os_type": "ANDROID",  // string, optional, enum: "ANDROID", "IOS", "OTHER", Operating System type of the device that the buyer is using.
      "os_version": "string"  // string, optional, minLength: 1, maxLength: 64, pattern: "^.*$", Operating System version of the device that the buyer is using.
    },
    "mobile_web": {
      "return_flow": "AUTO",  // string, optional, enum: "AUTO", "MANUAL", Merchant preference on how the buyer can navigate back to merchant website post approving the transaction on the PayPal App.
      "buyer_user_agent": "string"  // string, optional, minLength: 1, maxLength: 512, pattern: "^.*$", User agent from the request originating from the buyer's device. This will be used to identify the buyer's operating system and browser versions. NOTE: Merchants must not alter or modify the buyer's device user agent.
    }
  },
  "landing_page": "LOGIN",  // string, optional, enum: "LOGIN", "GUEST_CHECKOUT", "NO_PREFERENCE", "BILLING", The type of landing page to show on the PayPal site for customer checkout.
  "user_action": "CONTINUE",  // string, optional, enum: "CONTINUE", "PAY_NOW", Configures a <strong>Continue</strong> or <strong>Pay Now</strong> checkout flow.
  "payment_method_preference": "UNRESTRICTED",  // string, optional, enum: "UNRESTRICTED", "IMMEDIATE_PAYMENT_REQUIRED", The merchant-preferred payment methods.
  "order_update_callback_config": {
    "callback_events": [  // array of string, required
      "SHIPPING_ADDRESS"
    ],
    "callback_url": "string"  // string, format: uri, required, minLength: 10, maxLength: 2040, Merchant provided CallBack url.PayPal/Venmo will use this url to call the merchant back when the events occur .PayPal/Venmo expects a secured url usually in the https format.merchant can append the cart id or other params part of the url as query or path params.
  }
}
```
