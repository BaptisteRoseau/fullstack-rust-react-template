# Address

Represents an address entity.

```jsonc
{
  "id": "string",  // string, required
  "customer_id": "string",  // string, required, Paddle ID for the customer related to this address, prefixed with `ctm_`.
  "description": null,  // any, required
  "first_line": null,  // any, required
  "second_line": null,  // any, required
  "city": null,  // any, required
  "postal_code": null,  // any, required
  "region": null,  // any, required
  "country_code": null,  // any, required, Supported two-letter ISO 3166-1 alpha-2 country code for this address.
  "custom_data": null,  // any, required, Your own structured key-value data.
  "status": "active",  // string, required
  "created_at": "string",  // string, required
  "updated_at": "string",  // string, required
  "import_meta": null  // any, required
}
```
