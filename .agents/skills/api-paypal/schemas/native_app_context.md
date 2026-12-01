# native_app_context

Merchant provided, buyer's native app preferences to app switch to the PayPal
consumer app.

```jsonc
{
  "os_type": "ANDROID",  // string, optional, enum: "ANDROID", "IOS", "OTHER", Operating System type of the device that the buyer is using.
  "os_version": "string"  // string, optional, minLength: 1, maxLength: 64, pattern: "^.*$", Operating System version of the device that the buyer is using.
}
```
