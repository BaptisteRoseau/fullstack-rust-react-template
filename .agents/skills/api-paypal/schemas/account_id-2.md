# account_id-2

The PayPal payer ID, which is a masked version of the PayPal account number
intended for use with third parties. The account number is reversibly encrypted
and a proprietary variant of Base32 is used to encode the result.

```jsonc
"string"  // string, minLength: 13, maxLength: 13, pattern: "^[2-9A-HJ-NP-Z]{13}$", The PayPal payer ID, which is a masked version of the PayPal account number intended for use with third parties. The account number is reversibly encrypted and a proprietary variant of Base32 is used to encode the result.
```
