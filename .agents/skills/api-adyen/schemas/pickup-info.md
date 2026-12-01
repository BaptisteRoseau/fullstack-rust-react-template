# PickupInfo

```jsonc
{
  "city": "string",  // string, optional, The city where the car is rented. \* Format: ASCII \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `carRental.locationCity`
  "countryCode": "string",  // string, optional, The country where the car is rented, in [ISO 3166-1 alpha-2](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2) format. \* maxLength: 2 characters \* **additionalData key:** `carRental.locationCountry`
  "date": "string",  // string, format: date, optional, The pick-up date. \* minLength: 10 characters \* maxLength: 10 characters \* Format [ISO 8601](https://www.w3.org/TR/NOTE-datetime): yyyy-MM-dd \* **additionalData key:** `carRental.checkOutDate`
  "stateOrProvince": "string"  // string, optional, The state or province where the car is rented. \* maxLength: 3 characters \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `carRental.locationStateProvince`
}
```
