# RentalSurcharges

```jsonc
{
  "fuel": 0,  // integer (int64), optional, The fuel charges associated with the rental, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000 \* **additionalData key:** `carRental.fuelCharges`
  "insurance": 0,  // integer (int64), optional, Any insurance charges associated with the rental, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000 \* **additionalData key:** `carRental.insuranceCharges`
  "oneWayDropOff": 0  // integer (int64), optional, The charge for not returning a car to the original rental location, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000 \* **additionalData key:** `carRental.oneWayDropOffCharges`
}
```
