# ItemSubscription

Represents a subscription item.

```jsonc
{
  "status": "string",  // string, required, Status of this subscription item. Set automatically by Paddle.
  "quantity": 0.0,  // number, required, min: 1, Quantity of this item on the subscription.
  "recurring": false,  // boolean, required, Whether this is a recurring item. `false` if one-time.
  "created_at": "string",  // string, required, RFC 3339 datetime string of when this item was added to this subscription.
  "updated_at": "string",  // string, required, RFC 3339 datetime string of when this item was last updated on this subscription.
  "previously_billed_at": null,  // any, required, RFC 3339 datetime string of when this item was last billed.
  "next_billed_at": null,  // any, required, RFC 3339 datetime string of when this item is next scheduled to be billed.
  "trial_dates": null,  // any, required, Trial dates for this item.
  "price": {
    "id": "string",  // string, required
    "product_id": "string",  // string, required, Paddle ID for the product that this price is for, prefixed with `pro_`.
    "description": "string",  // string, required, minLength: 2, maxLength: 500, Internal description for this price, not shown to customers. Typically notes for your team.
    "type": "standard",  // string, required
    "name": null,  // any, required
    "billing_cycle": null,  // any, required, How often this price should be charged. `null` if price is non-recurring (one-time).
    "trial_period": null,  // any, required, Trial period for the product related to this price. The billing cycle begins once the trial period is over. `null` for no trial period. Requires `billing_cycle`.
    "tax_mode": "account_setting",  // string, required
    "unit_price": {
      "amount": "string",  // string, required, Amount in the lowest denomination for the currency, e.g. 10 USD = 1000 (cents). Although represented as a string, this value must be a valid integer.
      "currency_code": "USD"  // string, required, enum: "USD", "EUR", "GBP", "JPY", "AUD", "CAD", "CHF", "HKD", "SGD", "SEK", "ARS", "BRL", "CLP", "CNY", "COP", "CZK", "DKK", "HUF", "ILS", "INR", "KRW", "MXN", "NOK", "NZD", "PEN", "PLN", "RUB", "THB", "TRY", "TWD", "UAH", "VND", "ZAR", Supported three-letter ISO 4217 currency code.
    },
    "unit_price_overrides": [  // array of UnitPriceOverride, required
      {
        "country_codes": [  // array of CountryCode, required
          null
        ],
        "unit_price": {
          "amount": "string",  // string, required, Amount in the lowest denomination for the currency, e.g. 10 USD = 1000 (cents). Although represented as a string, this value must be a valid integer.
          "currency_code": "USD"  // string, required, enum: "USD", "EUR", "GBP", "JPY", "AUD", "CAD", "CHF", "HKD", "SGD", "SEK", "ARS", "BRL", "CLP", "CNY", "COP", "CZK", "DKK", "HUF", "ILS", "INR", "KRW", "MXN", "NOK", "NZD", "PEN", "PLN", "RUB", "THB", "TRY", "TWD", "UAH", "VND", "ZAR", Supported three-letter ISO 4217 currency code.
        }
      }
    ],
    "quantity": {
      "minimum": 1,  // integer, required, min: 1, max: 999999999, Minimum quantity of the product related to this price that can be bought. Required if `maximum` set.
      "maximum": 100  // integer, required, min: 1, max: 999999999, Maximum quantity of the product related to this price that can be bought. Required if `minimum` set. Must be greater than or equal to the `minimum` value.
    },
    "status": "active",  // string, required
    "custom_data": null,  // any, required, Your own structured key-value data.
    "import_meta": null,  // any, required, Import information for this entity. `null` if this entity is not imported.
    "created_at": "string",  // string, required
    "updated_at": "string"  // string, required
  },
  "product": {
    "id": "string",  // string, required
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
}
```
