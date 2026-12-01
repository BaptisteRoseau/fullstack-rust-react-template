# TransactionSubscriptionProductCreate

```jsonc
{
  "name": "string",  // string, required, minLength: 1, maxLength: 200, Name of this product.
  "description": null,  // any, optional, maxLength: 2048, Short description for this product.
  "tax_category": "digital-goods",  // string, required, enum: "digital-goods", "ebooks", "implementation-services", "professional-services", "saas", "software-programming-services", "standard", "training-services", "website-hosting", Tax category for this product. Used for charging the correct rate of tax. Selected tax category must be enabled on your Paddle account.
  "image_url": null,  // any, optional, Image for this product. Included in the checkout and on some customer documents.
  "custom_data": null  // any, optional, Your own structured key-value data.
}
```
