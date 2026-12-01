# Lodging

```jsonc
{
  "checkInDate": "string",  // string, format: date, optional, The check-in date. \* Min Length: 10 characters \* Max Length: 10 characters \* Format [ISO 8601](https://www.w3.org/TR/NOTE-datetime): yyyy-MM-dd \* **additionalData key:** `lodging.checkInDate`
  "checkOutDate": "string",  // string, format: date, optional, The check-out date. \* Min Length: 10 characters \* Max Length: 10 characters \* Format [ISO 8601](https://www.w3.org/TR/NOTE-datetime): yyyy-MM-dd \* **additionalData key:** `lodging.checkOutDate`
  "customerServicePhoneNumber": "string",  // string, optional, The toll-free phone number for the lodging customer service. \* Format: Alphanumeric \* For US and CA numbers must be 10 characters in length \* Must not start with a space \* Must not contain any special characters such as + or - \* Must not be all zeros. \* **additionalData key:** `lodging.customerServiceTollFreeNumber`
  "fireSafetyCompliance": false,  // boolean, optional, Indicates that the facility complies with the Hotel and Motel Fire Safety Act of 1990. \* **additionalData key:** `lodging.fireSafetyActIndicator`
  "folio": {
    "cashAdvances": 0,  // integer (int64), optional, The folio cash advances, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000 \* **additionalData key:** `lodging.folioCashAdvances`
    "number": "string"  // string, optional, The card acceptor's internal invoice or billing ID reference number. \* Format: Alphanumeric \* Must not start with a space \* Must not contain any special characters \* Must not be all zeros. \* **additionalData key:** `lodging.folioNumber`
  },
  "foodBeverageCharges": 0,  // integer (int64), optional, Any charges for food and beverages associated with the booking, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000 \* **additionalData key:** `lodging.foodBeverageCharges`
  "lodgingChargeType": "advanceDeposit",  // string, optional, enum: "advanceDeposit", "noShow", "stay", The category of lodging charges for the payment. \* **additionalData key:** `lodging.specialProgramCode`
  "noShow": false,  // boolean, optional, Indicates if the customer didn't check in for their booking. \* **additionalData key:** `lodging.noShowIndicator`
  "prepaidExpenses": 0,  // integer (int64), optional, The prepaid expenses for the booking, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000 \* **additionalData key:** `lodging.prepaidExpenses`
  "propertyPhoneNumber": "string",  // string, optional, The lodging property location's phone number. \* Format: Alphanumeric \* Min length: 10 characters \* For US and CA numbers must be 10 characters in length \* Must not start with a space \* Must not contain any special characters such as + or - \* Must not be all zeros. \* **additionalData key:** `lodging.propertyPhoneNumber`
  "renterName": "string",  // string, optional, The name of the person renting the room. \* Format: ASCII \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `lodging.renterName`
  "rooms": [  // array of Room, optional
    {
      "numberOfNights": 0,  // integer (int32), optional, The total number of nights the room is booked for. \* Format: Numeric \* Must be a number between 1 and 99 \* **additionalData key:** `lodging.room[N].numberOfNights`
      "rate": 0  // integer (int64), optional, Room rate per night, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000 \* **additionalData key:** `lodging.room[N].rate`
    }
  ],
  "totalRoomTax": 0,  // integer (int64), optional, The total room tax amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000 \* **additionalData key:** `lodging.totalRoomTax`
  "totalTax": 0  // integer (int64), optional, The total tax amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000 \* **additionalData key:** `lodging.totalTax`
}
```
