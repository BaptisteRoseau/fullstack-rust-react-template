# token

The tokenized payment source to fund a payment.

```jsonc
{
  "id": "string",  // string, required, minLength: 1, maxLength: 255, pattern: "^[0-9a-zA-Z_-]+$", The PayPal-generated ID for the token.
  "type": "BILLING_AGREEMENT"  // string, required, enum: "BILLING_AGREEMENT", The tokenization method that generated the ID.
}
```
