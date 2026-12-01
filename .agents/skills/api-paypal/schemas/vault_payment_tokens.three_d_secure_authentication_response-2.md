# vault_payment_tokens.three_d_secure_authentication_response-2

Results of 3D Secure Authentication.

```jsonc
{
  "authentication_status": "Y",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[0-9A-Z_]+$", enum: "Y", "N", "U", "A", "C", "R", "D", "I", Transactions status result identifier. The outcome of the issuer's authentication.
  "enrollment_status": "Y",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[0-9A-Z_]+$", enum: "Y", "N", "U", "B", Status of Authentication eligibility.
  "authentication_id": "string"  // string, optional, minLength: 1, maxLength: 255, pattern: "^[0-9a-zA-Z_-]+$", The externally received 3ds authentication id, to be returned in card detokenization response.
}
```
