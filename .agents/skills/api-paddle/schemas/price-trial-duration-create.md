# PriceTrialDurationCreate

```jsonc
{
  "interval": "string",  // string, required, Unit of time.
  "frequency": 0,  // integer, required, min: 1, Amount of time.
  "requires_payment_method": true,  // boolean, optional
  "unit_price": null,  // any, optional, Trial price. Customers are billed this amount for the duration of the trial period. Applies to all customers except those in countries with `unit_price_overrides`. If `null`, customers are not charged during the trial.
  "unit_price_overrides": [  // array of PriceTrialUnitPriceOverride, optional
    {
      "country_codes": [  // array of CountryCode, required
        null
      ],
      "unit_price": {
        "amount": "string",  // string, required, Amount in the lowest denomination for the currency, e.g. 10 USD = 1000 (cents). Although represented as a string, this value must be a valid integer.
        "currency_code": "USD"  // string, optional, enum: "USD", "EUR", "GBP", "JPY", "AUD", "CAD", "CHF", "HKD", "SGD", "SEK", "ARS", "BRL", "CLP", "CNY", "COP", "CZK", "DKK", "HUF", "ILS", "INR", "KRW", "MXN", "NOK", "NZD", "PEN", "PLN", "RUB", "THB", "TRY", "TWD", "UAH", "VND", "ZAR", Supported three-letter ISO 4217 currency code.
      }
    }
  ]
}
```
