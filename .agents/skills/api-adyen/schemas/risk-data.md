# RiskData

```jsonc
{
  "clientData": "string",  // string, optional, maxLength: 5000, Contains client-side data, like the device fingerprint, cookies, and specific browser settings.
  "customFields": null,  // object, optional, Any custom fields used as part of the input to configured risk rules.
  "fraudOffset": 0,  // integer (int32), optional, An integer value that is added to the normal fraud score. The value can be either positive or negative.
  "profileReference": "string"  // string, optional, The risk profile to assign to this payment. When left empty, the merchant-level account's default risk profile will be applied.
}
```
