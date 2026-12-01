# vault_payment_tokens.token_id_request

The Tokenized Payment Source representing a Request to Vault a Token.

```jsonc
{
  "id": "string",  // string, required, minLength: 1, maxLength: 255, pattern: "^[0-9A-Za-z_-]+$", The PayPal-generated ID for the token.
  "type": "SETUP_TOKEN"  // string, required, minLength: 1, maxLength: 255, pattern: "^[0-9A-Z_-]+$", enum: "SETUP_TOKEN", The tokenization method that generated the ID.
}
```
