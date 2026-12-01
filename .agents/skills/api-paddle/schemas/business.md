# Business

Represents a business entity.

```jsonc
{
  "id": "string",  // string, required
  "customer_id": "string",  // string, required, Paddle ID for the customer related to this business, prefixed with `ctm_`.
  "name": "string",  // string, required, minLength: 1, Name of this business.
  "company_number": null,  // any, required, maxLength: 1024, Company number for this business.
  "tax_identifier": null,  // any, required, maxLength: 1024, Tax or VAT Number for this business.
  "status": "active",  // string, required
  "contacts": [  // array of BusinessContactsItem, required
    {
      "name": "string",  // string, required, Full name of this contact.
      "email": "string"  // string, required, Email address for this contact.
    }
  ],
  "created_at": "string",  // string, required
  "updated_at": "string",  // string, required
  "custom_data": null,  // any, required, Your own structured key-value data.
  "import_meta": null  // any, required, Import information for this entity. `null` if this entity is not imported.
}
```
