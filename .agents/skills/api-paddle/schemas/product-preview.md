# ProductPreview

Represents a product (preview) entity.

```jsonc
{
  "id": null,  // any, required, Unique Paddle ID for this product, prefixed with `pro_`. The value is null for custom products being previewed.
  "name": "string",  // string, required, minLength: 1, maxLength: 200, Name of this product.
  "description": null,  // any, required, maxLength: 2048, Short description for this product.
  "type": "standard",  // string, required
  "tax_category": "digital-goods",  // string, required, enum: "digital-goods", "ebooks", "implementation-services", "professional-services", "saas", "software-programming-services", "standard", "training-services", "website-hosting", Tax category for this product. Used for charging the correct rate of tax. Selected tax category must be enabled on your Paddle account.
  "image_url": null,  // any, required, Image for this product. Included in the checkout and on some customer documents.
  "custom_data": null,  // any, required, Your own structured key-value data.
  "status": "active",  // string, required
  "import_meta": null,  // any, required, Import information for this entity. `null` if this entity is not imported.
  "created_at": "string",  // string, required
  "updated_at": "string"  // string, required
}
```
