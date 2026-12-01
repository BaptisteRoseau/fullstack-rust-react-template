# Room

```jsonc
{
  "numberOfNights": 0,  // integer (int32), optional, The total number of nights the room is booked for. \* Format: Numeric \* Must be a number between 1 and 99 \* **additionalData key:** `lodging.room[N].numberOfNights`
  "rate": 0  // integer (int64), optional, Room rate per night, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000 \* **additionalData key:** `lodging.room[N].rate`
}
```
