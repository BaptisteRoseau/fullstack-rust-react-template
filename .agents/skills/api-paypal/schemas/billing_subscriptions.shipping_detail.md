# billing_subscriptions.shipping_detail

The shipping details.

```jsonc
{
  "name": {
    "full_name": "string"  // string, optional, maxLength: 300, When the party is a person, the party's full name.
  },
  "type": "SHIPPING",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[0-9A-Z_]+$", enum: "SHIPPING", "PICKUP_IN_PERSON", "PICKUP_IN_STORE", "PICKUP_FROM_PERSON", A classification for the method of purchase fulfillment (e.g shipping, in-store pickup, etc). Either `type` or `options` may be present, but not both.
  "options": [  // array of billing_subscriptions.shipping_option, optional
    {
      "id": "string",  // string, required, maxLength: 127, A unique ID that identifies a payer-selected shipping option.
      "label": "string",  // string, required, maxLength: 127, A description that the payer sees, which helps them choose an appropriate shipping option. For example, `Free Shipping`, `USPS Priority Shipping`, `Expédition prioritaire USPS`, or `USPS yōuxiān fā huò`. Localize this description to the payer's locale.
      "type": "SHIPPING",  // string, optional, enum: "SHIPPING", "PICKUP", "PICKUP_IN_STORE", "PICKUP_FROM_PERSON", A classification for the method of purchase fulfillment.
      "amount": {
        "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
        "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
      },
      "selected": false  // boolean, required, If the API request sets `selected = true`, it represents the shipping option that the payee or merchant expects to be pre-selected for the payer when they first view the `shipping.options` in the PayPal Checkout experience. As part of the response if a `shipping.option` contains `selected=true`, it represents the shipping option that the payer selected during the course of checkout with PayPal. Only one `shipping.option` can be set to `selected=true`.
    }
  ],
  "address": {
    "address_line_1": "string",  // string, optional, maxLength: 300, The first line of the address, such as number and street, for example, `173 Drury Lane`. Needed for data entry, and Compliance and Risk checks. This field needs to pass the full address.
    "address_line_2": "string",  // string, optional, maxLength: 300, The second line of the address, for example, a suite or apartment number.
    "admin_area_2": "string",  // string, optional, maxLength: 120, A city, town, or village. Smaller than `admin_area_level_1`.
    "admin_area_1": "string",  // string, optional, maxLength: 300, The highest-level sub-division in a country, which is usually a province, state, or ISO-3166-2 subdivision. This data is formatted for postal delivery, for example, `CA` and not `California`. Value, by country, is:<ul><li>UK. A county.</li><li>US. A state.</li><li>Canada. A province.</li><li>Japan. A prefecture.</li><li>Switzerland. A *kanton*.</li></ul>
    "postal_code": "string",  // string, optional, maxLength: 60, The postal code, which is the ZIP code or equivalent. Typically required for countries with a postal code or an equivalent. See [postal code](https://en.wikipedia.org/wiki/Postal_code).
    "country_code": "string"  // string, format: ppaas_common_country_code_v2, required, minLength: 2, maxLength: 2, pattern: "^([A-Z]{2}|C2)$", The [2-character ISO 3166-1 code](/api/rest/reference/country-codes/) that identifies the country or region.<blockquote><strong>Note:</strong> The country code for Great Britain is <code>GB</code> and not <code>UK</code> as used in the top-level domain names for that country. Use the `C2` country code for China worldwide for comparable uncontrolled price (CUP) method, bank card, and cross-border transactions.</blockquote>
  }
}
```
