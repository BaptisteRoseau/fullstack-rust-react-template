# vault_instruction_base

Basic vault instruction specification that can be extended by specific payment
sources that supports vaulting.

```jsonc
{
  "store_in_vault": "ON_SUCCESS"  // string, optional, enum: "ON_SUCCESS", Defines how and when the payment source gets vaulted.
}
```
