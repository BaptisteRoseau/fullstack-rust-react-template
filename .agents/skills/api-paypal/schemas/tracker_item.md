# tracker_item

The details of the items in the shipment.

```jsonc
{
  "name": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^[\S\s]*$", The item name or title.
  "quantity": "string",  // string, optional, minLength: 1, maxLength: 10, pattern: "^[1-9][0-9]{0,9}$", The item quantity. Must be a whole number.
  "sku": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^[\S\s]*$", The stock keeping unit (SKU) for the item. This can contain unicode characters.
  "url": "string",  // string, format: uri, optional, minLength: 1, maxLength: 2048, The URL to the item being purchased. Visible to buyer and used in buyer experiences.
  "image_url": "string",  // string, format: uri, optional, minLength: 1, maxLength: 2048, The URL of the item's image. File type and size restrictions apply. An image that violates these restrictions will not be honored.
  "upc": {
    "type": "UPC-A",  // string, required, enum: "UPC-A", "UPC-B", "UPC-C", "UPC-D", "UPC-E", "UPC-2", "UPC-5", The Universal Product Code type.
    "code": "string"  // string, required, minLength: 6, maxLength: 17, pattern: "^[0-9]{0,17}$", The UPC product code of the item.
  }
}
```
