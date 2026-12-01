# apple_pay_payment_data

Information about the decrypted apple pay payment data for the token like
cryptogram, eci indicator.

```jsonc
{
  "cryptogram": "string",  // string, optional, minLength: 1, maxLength: 2000, pattern: "^.*$", Online payment cryptogram, as defined by 3D Secure. The pattern is defined by an external party and supports Unicode.
  "eci_indicator": "string",  // string, optional, minLength: 1, maxLength: 256, pattern: "^.*$", ECI indicator, as defined by 3- Secure. The pattern is defined by an external party and supports Unicode.
  "emv_data": "string",  // string, optional, minLength: 1, maxLength: 2000, pattern: "^.*$", Encoded Apple Pay EMV Payment Structure used for payments in China. The pattern is defined by an external party and supports Unicode.
  "pin": "string"  // string, optional, minLength: 1, maxLength: 2000, pattern: "^.*$", Bank Key encrypted Apple Pay PIN. The pattern is defined by an external party and supports Unicode.
}
```
