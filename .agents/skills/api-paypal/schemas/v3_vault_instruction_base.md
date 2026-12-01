# v3_vault_instruction_base

Base vaulting specification. The object can be extended for specific use cases
within each payment_source that supports vaulting.

```jsonc
{
  "store_in_vault": "ON_SUCCESS"  // string, required, enum: "ON_SUCCESS", Defines how and when the payment source gets vaulted.
}
```
