# universal_product_code

The Universal Product Code of the item.

```jsonc
{
  "type": "UPC-A",  // string, required, enum: "UPC-A", "UPC-B", "UPC-C", "UPC-D", "UPC-E", "UPC-2", "UPC-5", The Universal Product Code type.
  "code": "string"  // string, required, minLength: 6, maxLength: 17, pattern: "^[0-9]{0,17}$", The UPC product code of the item.
}
```
