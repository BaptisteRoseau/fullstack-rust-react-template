# CarRental

```jsonc
{
  "customerServicePhoneNumber": "string",  // string, optional, The customer service phone number of the car rental company. \* Format: Alphanumeric \* maxLength: 17 \* For US and CA numbers must be 10 characters in length \* Must not contain any special characters such as + or - \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `carRental.customerServiceTollFreeNumber`
  "noShow": false,  // boolean, optional, Indicates if the customer didn't pick up their rental car. \* **additionalData key:** `carRental.noShowIndicator`
  "pickupInfo": {
    "city": "string",  // string, optional, The city where the car is rented. \* Format: ASCII \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `carRental.locationCity`
    "countryCode": "string",  // string, optional, The country where the car is rented, in [ISO 3166-1 alpha-2](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2) format. \* maxLength: 2 characters \* **additionalData key:** `carRental.locationCountry`
    "date": "string",  // string, format: date, optional, The pick-up date. \* minLength: 10 characters \* maxLength: 10 characters \* Format [ISO 8601](https://www.w3.org/TR/NOTE-datetime): yyyy-MM-dd \* **additionalData key:** `carRental.checkOutDate`
    "stateOrProvince": "string"  // string, optional, The state or province where the car is rented. \* maxLength: 3 characters \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `carRental.locationStateProvince`
  },
  "rateType": "daily",  // string, optional, enum: "daily", "weekly", Indicates whether the rental rate is daily or weekly. \* **additionalData key:** `carRental.rateIndicator`
  "rentalAgreementNumber": "string",  // string, optional, The rental agreement number for the car rental. \* Format: ASCII \* maxLength: 9 characters \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `carRental.rentalAgreementNumber`
  "rentalClassId": "string",  // string, optional, The classification of the rental car. \* Format: Alphanumeric \* maxLength: 4 characters \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `carRental.rentalClassId`
  "rentalDays": 0,  // integer (int32), optional, The number of days the car is rented for. \* Format: Numeric \* Max value: 9999 \* **additionalData key:** `carRental.daysRented`
  "rentalRate": 0,  // integer (int64), optional, Rental rate, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000 \* Frequency of the rental rate is specified in the rateType field. \* **additionalData key:** `carRental.rate`
  "rentalSurcharges": {
    "fuel": 0,  // integer (int64), optional, The fuel charges associated with the rental, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000 \* **additionalData key:** `carRental.fuelCharges`
    "insurance": 0,  // integer (int64), optional, Any insurance charges associated with the rental, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000 \* **additionalData key:** `carRental.insuranceCharges`
    "oneWayDropOff": 0  // integer (int64), optional, The charge for not returning a car to the original rental location, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000 \* **additionalData key:** `carRental.oneWayDropOffCharges`
  },
  "renterName": "string",  // string, required, The name of the person renting the car. \* Format: ASCII \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `carRental.renterName`
  "returnInfo": {
    "city": "string",  // string, optional, The city where the car must be returned. \* Format: ASCII \* maxLength: 18 characters \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `carRental.returnCity`
    "countryCode": "string",  // string, optional, The country where the car must be returned, in [ISO 3166-1 alpha-2](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2) format. \* maxLength: 2 characters \* **additionalData key:** `carRental.returnCountry`
    "date": "string",  // string, format: date, optional, The date by which the car must be returned. \* minLength: 10 characters \* maxLength: 10 characters \* Format [ISO 8601](https://www.w3.org/TR/NOTE-datetime): yyyy-MM-dd \* **additionalData key:** `carRental.returnDate`
    "locationId": "string",  // string, optional, The agency code, phone number, or address abbreviation. \* Format: ASCII \* maxLength: 10 characters \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `carRental.returnLocationId`
    "stateOrProvince": "string"  // string, optional, The state or province where the car must be returned. \* Format: ASCII \* maxLength: 3 characters \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `carRental.returnStateProvince`
  },
  "taxExempt": false  // boolean, optional, Indicates if the goods or services were tax-exempt, or if tax was not collected. \* **additionalData key:** `carRental.taxExemptIndicator`
}
```
