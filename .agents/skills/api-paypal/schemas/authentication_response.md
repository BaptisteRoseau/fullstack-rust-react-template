# authentication_response

Results of Authentication such as 3D Secure.

```jsonc
{
  "liability_shift": "NO",  // string, optional, enum: "NO", "POSSIBLE", "UNKNOWN", Liability shift indicator. The outcome of the issuer's authentication.
  "three_d_secure": {
    "authentication_status": "string",  // string, optional
    "enrollment_status": "string"  // string, optional
  }
}
```
