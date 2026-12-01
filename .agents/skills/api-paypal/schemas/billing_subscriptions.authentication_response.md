# billing_subscriptions.authentication_response

Results of Authentication such as 3D Secure.

```jsonc
{
  "liability_shift": "NO",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[0-9A-Z_]+$", enum: "NO", "POSSIBLE", "UNKNOWN", Liability shift indicator. The outcome of the issuer's authentication.
  "three_d_secure": {
    "authentication_status": "Y",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[0-9A-Z_]+$", enum: "Y", "N", "U", "A", "C", "R", "D", "I", Transactions status result identifier. The outcome of the issuer's authentication.
    "enrollment_status": "Y"  // string, optional, minLength: 1, maxLength: 255, pattern: "^[0-9A-Z_]+$", enum: "Y", "N", "U", "B", Status of Authentication eligibility.
  }
}
```
