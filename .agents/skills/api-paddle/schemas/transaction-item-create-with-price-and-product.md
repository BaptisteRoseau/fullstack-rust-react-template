# TransactionItemCreateWithPriceAndProduct

Add a non-catalog price for a non-catalog product in your catalog to a
transaction. In this case, the product and price that you're billing for are
specific to this transaction.

```jsonc
{
  "quantity": 0,  // integer, required, min: 1, Quantity of this item on the transaction.
  "proration": null,  // any, optional, How proration was calculated for this item. Populated when a transaction is created from a subscription change, where `proration_billing_mode` was `prorated_immediately` or `prorated_next_billing_period`. Set automatically by Paddle.
  "price": {
    "description": "string",  // string, required, minLength: 2, maxLength: 500, Internal description for this price, not shown to customers. Typically notes for your team.
    "name": null,  // any, optional, minLength: 1, maxLength: 150, Name of this price, shown to customers at checkout and on invoices. Typically describes how often the related product bills.
    "billing_cycle": null,  // any, optional, How often this price should be charged. `null` if price is non-recurring (one-time).
    "trial_period": null,  // any, optional, Trial period for the product related to this price. The billing cycle begins once the trial period is over. `null` for no trial period. Requires `billing_cycle`.
    "tax_mode": "account_setting",  // string, optional
    "unit_price": {
      "amount": "string",  // string, required, Amount in the lowest denomination for the currency, e.g. 10 USD = 1000 (cents). Although represented as a string, this value must be a valid integer.
      "currency_code": "USD"  // string, required, enum: "USD", "EUR", "GBP", "JPY", "AUD", "CAD", "CHF", "HKD", "SGD", "SEK", "ARS", "BRL", "CLP", "CNY", "COP", "CZK", "DKK", "HUF", "ILS", "INR", "KRW", "MXN", "NOK", "NZD", "PEN", "PLN", "RUB", "THB", "TRY", "TWD", "UAH", "VND", "ZAR", Supported three-letter ISO 4217 currency code.
    },
    "unit_price_overrides": [  // array of UnitPriceOverride, optional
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
    "custom_data": null,  // any, optional, Your own structured key-value data.
    "product": {
      "name": "string",  // string, required, minLength: 1, maxLength: 200, Name of this product.
      "description": null,  // any, optional, maxLength: 2048, Short description for this product.
      "tax_category": "digital-goods",  // string, required, enum: "digital-goods", "ebooks", "implementation-services", "professional-services", "saas", "software-programming-services", "standard", "training-services", "website-hosting", Tax category for this product. Used for charging the correct rate of tax. Selected tax category must be enabled on your Paddle account.
      "image_url": null,  // any, optional, Image for this product. Included in the checkout and on some customer documents.
      "custom_data": null  // any, optional, Your own structured key-value data.
    }
  }
}
```
