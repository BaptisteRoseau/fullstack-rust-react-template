# TransactionItem

```jsonc
{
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
  "quantity": 0,  // integer, required, Quantity of this item on the transaction.
  "proration": null  // any, required, How proration was calculated for this item. Populated when a transaction is created from a subscription change, where `proration_billing_mode` was `prorated_immediately` or `prorated_next_billing_period`. Set automatically by Paddle.
}
```
