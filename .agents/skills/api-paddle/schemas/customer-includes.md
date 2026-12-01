# CustomerIncludes

Represents a customer entity with included entities.

```jsonc
{
  "id": "string",  // string, required
  "name": null,  // any, required, Full name of this customer. Required when creating transactions where `collection_mode` is `manual` (invoices).
  "email": "string",  // string, required, Email address for this customer.
  "marketing_consent": false,  // boolean, required, Whether this customer opted into marketing from you. `false` unless customers check the marketing consent box when using Paddle Checkout. Set automatically by Paddle.
  "status": "active",  // string, required
  "custom_data": null,  // any, required, Your own structured key-value data.
  "locale": "en",  // string, required, Valid IETF BCP 47 short form locale tag. If omitted, defaults to `en`.
  "created_at": "string",  // string, required
  "updated_at": "string",  // string, required
  "import_meta": null  // any, required, Import information for this entity. `null` if this entity is not imported.
}
```
