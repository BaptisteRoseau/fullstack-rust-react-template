# Airline

```jsonc
{
  "agency": {
    "invoiceNumber": "string",  // string, optional, The reference number for the invoice, issued by the agency. \* Encoding: ASCII \* minLength: 1 character \* maxLength: 6 characters \* **additionalData key:** `airline.agency_invoice_number`
    "planName": "string"  // string, optional, The two-letter agency plan identifier. \* Encoding: ASCII \* minLength: 2 characters \* maxLength: 2 characters \* **additionalData key:** `airline.agency_plan_name`
  },
  "boardingFee": 0,  // integer (int64), optional, The amount charged for boarding the plane, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* Encoding: Numeric \* minLength: 1 character \* maxLength: 11 characters \* **additionalData key:** `airline.boarding_fee`
  "code": "string",  // string, optional, The [IATA](https://www.iata.org/services/pages/codes.aspx) 3-digit accounting code (PAX) that identifies the carrier. \* Format: IATA 3-digit accounting code (PAX) \* Example: KLM = 074 \* minLength: 3 characters \* maxLength: 3 characters \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `airline.airline_code`
  "computerizedReservationSystem": "string",  // string, optional, The [CRS](https://en.wikipedia.org/wiki/Computer_reservation_system) used to make the reservation and purchase the ticket. \* Encoding: ASCII \* minLength: 4 characters \* maxLength: 4 characters \* **additionalData key:** `airline.computerized_reservation_system`
  "customerReferenceNumber": "string",  // string, optional, The alphanumeric customer reference number. \* Encoding: ASCII \* maxLength: 20 characters \* If you send more than 20 characters, the customer reference number is truncated \* Must not start with a space or be all spaces. \* **additionalData key:** `airline.customer_reference_number`
  "designatorCode": "string",  // string, optional, The [IATA](https://www.iata.org/services/pages/codes.aspx) 2-letter accounting code (PAX) that identifies the carrier. \* Encoding: ASCII \* Example: KLM = KL \* minLength: 2 characters \* maxLength: 2 characters \* Must not start with a space or be all spaces. \* **additionalData key:** `airline.airline_designator_code`
  "documentType": "string",  // string, optional, A code that identifies the type of item bought. The description of the code can appear on credit card statements. \* Encoding: ASCII \* Example: Passenger ticket = 01 \* minLength: 2 characters \* maxLength: 2 characters \* **additionalData key:** `airline.document_type`
  "flightDate": "string",  // string, format: date-time, optional, The flight departure date. Time is optional. \* Format for date only: `yyyy-MM-dd` \* Format for date and time: `yyyy-MM-ddTHH:mm` \* Use local time of departure airport. \* minLength: 10 characters \* maxLength: 16 characters \* **additionalData key:** `airline.flight_date`
  "legs": [  // array of Leg, optional
    {
      "carrierCode": "string",  // string, optional, The [IATA](https://www.iata.org/services/pages/codes.aspx) 2-letter accounting code (PAX) that identifies the carrier. This field is required if the airline data includes leg details. \* Example: KLM = KL \* minLength: 2 characters \* maxLength: 2 characters \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `airline.leg[N].carrier_code`
      "classOfTravel": "string",  // string, optional, A one-letter travel class identifier. The following are common: \* F: first class \* J: business class \* Y: economy class \* W: premium economy  \* Encoding: ASCII \* minLength: 1 character \* maxLength: 1 character \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `airline.leg[N].class_of_travel`
      "dateOfTravel": "string",  // string, format: date-time, optional, Date and time of travel in format `yyyy-MM-ddTHH:mm`. \* Use local time of departure airport. \* minLength: 16 characters \* maxLength: 16 characters \* **additionalData key:** `airline.leg[N].date_of_travel`
      "departureAirportCode": "string",  // string, optional, The [IATA](https://www.iata.org/services/pages/codes.aspx) three-letter airport code of the departure airport. This field is required if the airline data includes leg details.  \* Encoding: ASCII \* Example: Amsterdam = AMS \* minLength: 3 characters \* maxLength: 3 characters \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `airline.leg[N].depart_airport`
      "departureTax": 0,  // integer (int64), optional, The amount of [departure tax](https://en.wikipedia.org/wiki/Departure_tax) charged, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* Encoding: Numeric \* minLength: 1 \* maxLength: 11 \* Must not be all zeros. \* **additionalData key:** `airline.leg[N].depart_tax`
      "destinationAirportCode": "string",  // string, optional, The [IATA](https://www.iata.org/services/pages/codes.aspx) 3-letter airport code of the destination airport. This field is required if the airline data includes leg details. \* Example: Amsterdam = AMS \* Encoding: ASCII \* minLength: 3 characters \* maxLength: 3 characters \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `airline.leg[N].destination_code`
      "fareBasisCode": "string",  // string, optional, The [fare basis code](https://en.wikipedia.org/wiki/Fare_basis_code), alphanumeric. \* minLength: 1 character \* maxLength: 15 characters \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `airline.leg[N].fare_base_code`
      "flightNumber": "string",  // string, optional, The flight identifier. \* minLength: 1 character \* maxLength: 5 characters \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `airline.leg[N].flight_number`
      "stopOverCode": "string"  // string, optional, A one-letter code that indicates whether the passenger is entitled to make a stopover. Can be a space, O if the passenger is entitled to make a stopover, or X if they are not. \* Encoding: ASCII \* minLength: 1 character \* maxLength: 1 character \* **additionalData key:** `airline.leg[N].stop_over_code`
    }
  ],
  "passengerName": "string",  // string, required, The passenger's name, initials, and title. \* Format: last name + first name or initials + title \* Example: *FLYER / MARY MS* \* minLength: 1 character \* maxLength: 20 characters \* If you send more than 20 characters, the name is truncated \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `airline.passenger_name`
  "passengers": [  // array of Passenger, optional
    {
      "dateOfBirth": "string",  // string, format: date, optional, The passenger's date of birth. \* Format `yyyy-MM-dd` \* minLength: 10 \* maxLength: 10 \* **additionalData key:** `airline.passenger[N].date_of_birth`
      "firstName": "string",  // string, optional, The passenger's first name. \> This field is required if the airline data includes passenger details or leg details. \* Encoding: ASCII \* **additionalData key:** `airline.passenger[N].first_name`
      "lastName": "string",  // string, optional, The passenger's last name. \> This field is required if the airline data includes passenger details or leg details. \* Encoding: ASCII \* **additionalData key:** `airline.passenger[N].last_name`
      "phoneNumber": "string",  // string, optional, The passenger's phone number, including country code. This is an alphanumeric field that can include the '+' and '-' signs. \* Encoding: ASCII \* minLength: 3 characters \* maxLength: 30 characters \* **additionalData key:** `airline.passenger[N].phone_number`
      "travellerType": "string"  // string, optional, The IATA passenger type code (PTC). \* Encoding: ASCII \* minLength: 3 characters \* maxLength: 6 characters \* **additionalData key:** `airline.passenger[N].traveller_type`
    }
  ],
  "ticket": {
    "issueAddress": "string",  // string, optional, The address of the organization that issued the ticket. \* minLength: 0 characters \* maxLength: 16 characters \* **additionalData key:** `airline.ticket_issue_address`
    "issueDate": "string",  // string, format: date, optional, The date that the ticket was issued to the passenger. \* minLength: 10 characters \* maxLength: 10 characters \* Format [ISO 8601](https://www.w3.org/TR/NOTE-datetime): yyyy-MM-dd \* **additionalData key:** `airline.issue_date`
    "number": "string"  // string, optional, The ticket's unique identifier. \* minLength: 1 character \* maxLength: 15 characters \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `airline.ticket_number`
  },
  "travelAgency": {
    "code": "string",  // string, optional, The unique identifier from IATA or ARC for the travel agency that issues the ticket. \* Encoding: ASCII \* minLength: 1 character \* maxLength: 8 characters \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `airline.travel_agency_code`
    "name": "string"  // string, optional, The name of the travel agency.  \* Encoding: ASCII \* minLength: 1 character \* maxLength: 25 characters \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `airline.travel_agency_name`
  }
}
```
