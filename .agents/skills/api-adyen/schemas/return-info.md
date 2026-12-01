# ReturnInfo

```jsonc
{
  "city": "string",  // string, optional, The city where the car must be returned. \* Format: ASCII \* maxLength: 18 characters \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `carRental.returnCity`
  "countryCode": "string",  // string, optional, The country where the car must be returned, in [ISO 3166-1 alpha-2](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2) format. \* maxLength: 2 characters \* **additionalData key:** `carRental.returnCountry`
  "date": "string",  // string, format: date, optional, The date by which the car must be returned. \* minLength: 10 characters \* maxLength: 10 characters \* Format [ISO 8601](https://www.w3.org/TR/NOTE-datetime): yyyy-MM-dd \* **additionalData key:** `carRental.returnDate`
  "locationId": "string",  // string, optional, The agency code, phone number, or address abbreviation. \* Format: ASCII \* maxLength: 10 characters \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `carRental.returnLocationId`
  "stateOrProvince": "string"  // string, optional, The state or province where the car must be returned. \* Format: ASCII \* maxLength: 3 characters \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `carRental.returnStateProvince`
}
```
