# billing_subscriptions.three_d_secure_authentication_response

Results of 3D Secure Authentication.

```jsonc
{
  "authentication_status": "Y",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[0-9A-Z_]+$", enum: "Y", "N", "U", "A", "C", "R", "D", "I", Transactions status result identifier. The outcome of the issuer's authentication.
  "enrollment_status": "Y"  // string, optional, minLength: 1, maxLength: 255, pattern: "^[0-9A-Z_]+$", enum: "Y", "N", "U", "B", Status of Authentication eligibility.
}
```
