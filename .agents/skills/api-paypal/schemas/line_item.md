# line_item

The line items for this purchase. If your merchant account has been configured
for Level 3 processing this field will be passed to the processor on your
behalf.

```jsonc
{
  "name": "string",  // string, required, minLength: 1, maxLength: 127, pattern: "^[\S\s]*$", The item name or title.
  "quantity": "string",  // string, required, minLength: 0, maxLength: 10, pattern: "^[1-9][0-9]{0,9}$", The item quantity. Must be a whole number.
  "description": "string",  // string, optional, minLength: 0, maxLength: 2048, pattern: "^[\S\s]*$", The detailed item description.
  "sku": "string",  // string, optional, minLength: 0, maxLength: 127, pattern: "^[\S\s]*$", The stock keeping unit (SKU) for the item.
  "url": "string",  // string, format: uri, optional, minLength: 1, maxLength: 2048, The URL to the item being purchased. Visible to buyer and used in buyer experiences.
  "image_url": "string",  // string, format: uri, optional, minLength: 1, maxLength: 2048, The URL of the item's image. File type and size restrictions apply. An image that violates these restrictions will not be honored.
  "upc": {
    "type": "UPC-A",  // string, required, enum: "UPC-A", "UPC-B", "UPC-C", "UPC-D", "UPC-E", "UPC-2", "UPC-5", The Universal Product Code type.
    "code": "string"  // string, required, minLength: 6, maxLength: 17, pattern: "^[0-9]{0,17}$", The UPC product code of the item.
  },
  "billing_plan": {
    "billing_cycles": [  // array of billing_cycle, required
      {
        "tenure_type": "REGULAR",  // string, required, enum: "REGULAR", "TRIAL", The tenure type of the billing cycle identifies if the billing cycle is a trial(free or discounted) or regular billing cycle.
        "pricing_scheme": {
          "price": {
            "currency_code": "string",  // string, required, minLength: 3, maxLength: 3, pattern: "^[\S\s]*$", The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
            "value": "string"  // string, required, minLength: 0, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
          },
          "pricing_model": "FIXED",  // string, required, enum: "FIXED", "VARIABLE", "AUTO_RELOAD", The pricing model for the billing cycle.
          "reload_threshold_amount": {
            "currency_code": "string",  // string, required, minLength: 3, maxLength: 3, pattern: "^[\S\s]*$", The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
            "value": "string"  // string, required, minLength: 0, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
          }
        },
        "total_cycles": 1,  // integer, optional, min: 0, max: 999, The number of times this billing cycle gets executed. Trial billing cycles can only be executed a finite number of times (value between <code>1</code> and <code>999</code> for <code>total_cycles</code>). Regular billing cycles can be executed infinite times (value of <code>0</code> for <code>total_cycles</code>) or a finite number of times (value between <code>1</code> and <code>999</code> for <code>total_cycles</code>).
        "sequence": 1,  // integer, optional, min: 1, max: 3, The order in which this cycle is to run among other billing cycles. For example, a trial billing cycle has a `sequence` of `1` while a regular billing cycle has a `sequence` of `2`, so that trial cycle runs before the regular cycle.
        "start_date": "string"  // string, optional
      }
    ],
    "setup_fee": {
      "currency_code": "string",  // string, required, minLength: 3, maxLength: 3, pattern: "^[\S\s]*$", The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
      "value": "string"  // string, required, minLength: 0, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
    },
    "name": "string"  // string, optional, minLength: 1, maxLength: 127, pattern: "^[A-Za-z0-9() +',.:-]+$", Name of the recurring plan.
  },
  "unit_amount": {
    "currency_code": "string",  // string, required, minLength: 3, maxLength: 3, pattern: "^[\S\s]*$", The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
    "value": "string"  // string, required, minLength: 0, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
  },
  "tax": {
    "currency_code": "string",  // string, required, minLength: 3, maxLength: 3, pattern: "^[\S\s]*$", The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
    "value": "string"  // string, required, minLength: 0, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
  },
  "commodity_code": "string",  // string, optional, minLength: 1, maxLength: 12, pattern: "^[a-zA-Z0-9_'.-]*$", Code used to classify items purchased and track the total amount spent across various categories of products and services. Different corporate purchasing organizations may use different standards, but the United Nations Standard Products and Services Code (UNSPSC) is frequently used.
  "discount_amount": {
    "currency_code": "string",  // string, required, minLength: 3, maxLength: 3, pattern: "^[\S\s]*$", The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
    "value": "string"  // string, required, minLength: 0, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
  },
  "total_amount": {
    "currency_code": "string",  // string, required, minLength: 3, maxLength: 3, pattern: "^[\S\s]*$", The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
    "value": "string"  // string, required, minLength: 0, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
  },
  "unit_of_measure": "string"  // string, optional, minLength: 1, maxLength: 12, pattern: "^[a-zA-Z0-9_'.-]*$", Unit of measure is a standard used to express the magnitude of a quantity in international trade. Most commonly used (but not limited to) examples are: Acre (ACR), Ampere (AMP), Centigram (CGM), Centimetre (CMT), Cubic inch (INQ), Cubic metre (MTQ), Fluid ounce (OZA), Foot (FOT), Hour (HUR), Item (ITM), Kilogram (KGM), Kilometre (KMT), Kilowatt (KWT), Liquid gallon (GLL), Liter (LTR), Pounds (LBS), Square foot (FTK).
}
```
