# vault_id

The PayPal-generated ID for the vaulted payment source. This ID should be stored
on the merchant's server so the saved payment source can be used for future
transactions.

```jsonc
"string"  // string, minLength: 1, maxLength: 255, pattern: "^[0-9a-zA-Z_-]+$", The PayPal-generated ID for the vaulted payment source. This ID should be stored on the merchant's server so the saved payment source can be used for future transactions.
```
