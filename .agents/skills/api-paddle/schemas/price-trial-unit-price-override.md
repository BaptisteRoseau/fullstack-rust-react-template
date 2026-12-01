# PriceTrialUnitPriceOverride

Override price for the trial period. Customers located in the listed countries
are charged the override price during the trial.

```jsonc
{
  "country_codes": [  // array of CountryCode, required
    null
  ],
  "unit_price": {
    "amount": "string",  // string, required, Amount in the lowest denomination for the currency, e.g. 10 USD = 1000 (cents). Although represented as a string, this value must be a valid integer.
    "currency_code": "USD"  // string, optional, enum: "USD", "EUR", "GBP", "JPY", "AUD", "CAD", "CHF", "HKD", "SGD", "SEK", "ARS", "BRL", "CLP", "CNY", "COP", "CZK", "DKK", "HUF", "ILS", "INR", "KRW", "MXN", "NOK", "NZD", "PEN", "PLN", "RUB", "THB", "TRY", "TWD", "UAH", "VND", "ZAR", Supported three-letter ISO 4217 currency code.
  }
}
```
