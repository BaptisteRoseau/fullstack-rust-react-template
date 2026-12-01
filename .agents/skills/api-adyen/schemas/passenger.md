# Passenger

```jsonc
{
  "dateOfBirth": "string",  // string, format: date, optional, The passenger's date of birth. \* Format `yyyy-MM-dd` \* minLength: 10 \* maxLength: 10 \* **additionalData key:** `airline.passenger[N].date_of_birth`
  "firstName": "string",  // string, optional, The passenger's first name. \> This field is required if the airline data includes passenger details or leg details. \* Encoding: ASCII \* **additionalData key:** `airline.passenger[N].first_name`
  "lastName": "string",  // string, optional, The passenger's last name. \> This field is required if the airline data includes passenger details or leg details. \* Encoding: ASCII \* **additionalData key:** `airline.passenger[N].last_name`
  "phoneNumber": "string",  // string, optional, The passenger's phone number, including country code. This is an alphanumeric field that can include the '+' and '-' signs. \* Encoding: ASCII \* minLength: 3 characters \* maxLength: 30 characters \* **additionalData key:** `airline.passenger[N].phone_number`
  "travellerType": "string"  // string, optional, The IATA passenger type code (PTC). \* Encoding: ASCII \* minLength: 3 characters \* maxLength: 6 characters \* **additionalData key:** `airline.passenger[N].traveller_type`
}
```
