# level_2_card_processing_data

The level 2 card processing data collections. If your merchant account has been
configured for Level 2 processing this field will be passed to the processor on
your behalf. Please contact your PayPal Technical Account Manager to define
level 2 data for your business.

```jsonc
{
  "invoice_id": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^[\w‘\-.,":;\!?]*$", Use this field to pass a purchase identification value of up to 127 ASCII characters. The length of this field will be adjusted to meet network specifications (25chars for Visa and Mastercard, 17chars for Amex), and the original invoice ID will still be displayed in your existing reports.
  "tax_total": {
    "currency_code": "string",  // string, required, minLength: 3, maxLength: 3, pattern: "^[\S\s]*$", The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
    "value": "string"  // string, required, minLength: 0, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
  }
}
```
