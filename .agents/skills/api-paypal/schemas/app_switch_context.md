# app_switch_context

Merchant provided details of the native app or mobile web browser to facilitate
buyer's app switch to the PayPal consumer app.

```jsonc
{
  "native_app": {
    "os_type": "ANDROID",  // string, optional, enum: "ANDROID", "IOS", "OTHER", Operating System type of the device that the buyer is using.
    "os_version": "string"  // string, optional, minLength: 1, maxLength: 64, pattern: "^.*$", Operating System version of the device that the buyer is using.
  },
  "mobile_web": {
    "return_flow": "AUTO",  // string, optional, enum: "AUTO", "MANUAL", Merchant preference on how the buyer can navigate back to merchant website post approving the transaction on the PayPal App.
    "buyer_user_agent": "string"  // string, optional, minLength: 1, maxLength: 512, pattern: "^.*$", User agent from the request originating from the buyer's device. This will be used to identify the buyer's operating system and browser versions. NOTE: Merchants must not alter or modify the buyer's device user agent.
  }
}
```
