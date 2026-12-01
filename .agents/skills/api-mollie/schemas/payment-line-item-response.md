# payment-line-item-response

```jsonc
{
  "type": "physical",  // string, optional, enum: "physical", "digital", "shipping_fee", "discount", "store_credit", "gift_card", "surcharge", "tip", The type of product purchased. For example, a physical or a digital product.  The `tip` payment line type is not available when creating a payment.
  "description": "LEGO 4440 Forest Police Station",  // string, required, A description of the line item. For example *LEGO 4440 Forest Police Station*.
  "quantity": 1,  // integer, required, min: 1, The number of items.
  "quantityUnit": "pcs",  // string, optional, The unit for the quantity. For example *pcs*, *kg*, or *cm*.
  "unitPrice": {
    "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
    "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
  },
  "discountAmount": {
    "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
    "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
  },
  "totalAmount": {
    "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
    "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
  },
  "vatRate": "21.00",  // string, optional, The VAT rate applied to the line, for example `21.00` for 21%. The vatRate should be passed as a string and not as a float, to ensure the correct number of decimals are passed.
  "vatAmount": {
    "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
    "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
  },
  "sku": "9780241661628",  // string, optional, maxLength: 64, The SKU, EAN, ISBN or UPC of the product sold.
  "categories": [  // array of line-categories-response, optional
    "eco"
  ],
  "imageUrl": "https://...",  // string, optional, A link pointing to an image of the product sold.
  "productUrl": "https://..."  // string, optional, A link pointing to the product page in your web shop of the product sold.
}
```
