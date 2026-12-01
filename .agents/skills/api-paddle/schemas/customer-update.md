# CustomerUpdate

Represents a customer entity when updating customers.

```jsonc
{
  "name": null,  // any, optional, Full name of this customer. Required when creating transactions where `collection_mode` is `manual` (invoices).
  "email": "string",  // string, optional, Email address for this customer.
  "marketing_consent": false,  // boolean, optional, Whether this customer opted into marketing from you. `false` unless customers check the marketing consent box when using Paddle Checkout. Set automatically by Paddle.
  "status": "active",  // string, optional, enum: "active", "archived", Whether this entity can be used in Paddle.
  "custom_data": null,  // any, optional, Your own structured key-value data.
  "locale": "en",  // string, optional, Valid IETF BCP 47 short form locale tag.
  "import_meta": null  // any, optional, Import information for this entity. `null` if this entity is not imported.
}
```
