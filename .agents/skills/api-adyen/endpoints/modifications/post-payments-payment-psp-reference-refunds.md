# POST /payments/{paymentPspReference}/refunds

## Extensions

| Extension | Value |
| --- | --- |
| `sortIndex` | `4` |
| `methodName` | `refundCapturedPayment` |

| | |
| --- | --- |
| **Method** | `POST` |
| **URL** | `/payments/{paymentPspReference}/refunds` |
| **Full URL** | `https://checkout-test.adyen.com/v72/payments/{paymentPspReference}/refunds` |
| **Auth** | BasicAuth; ApiKeyAuth |
| **Request Content-Type** | `application/json` |

## Input

### Path Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `paymentPspReference` | string | Yes | The [`pspReference`](https://docs.adyen.com/api-explorer/Checkout/latest/post/payments#responses-200-pspReference) of the payment that you want to refund. |

### Payload

```jsonc
{
  "amount": {
    "currency": "string",  // string, required, minLength: 3, maxLength: 3, The three-character [ISO currency code](https://docs.adyen.com/development-resources/currency-codes#currency-codes) of the amount.
    "value": 0  // integer (int64), required, The numeric value of the amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes#minor-units).
  },
  "applicationInfo": {
    "adyenLibrary": {
      "name": "string",  // string, optional, Name of the field. For example, Name of External Platform.
      "version": "string"  // string, optional, Version of the field. For example, Version of External Platform.
    },
    "adyenPaymentSource": {
      "name": "string",  // string, optional, Name of the field. For example, Name of External Platform.
      "version": "string"  // string, optional, Version of the field. For example, Version of External Platform.
    },
    "externalPlatform": {
      "integrator": "string",  // string, optional, External platform integrator.
      "name": "string",  // string, optional, Name of the field. For example, Name of External Platform.
      "version": "string"  // string, optional, Version of the field. For example, Version of External Platform.
    },
    "merchantApplication": {
      "name": "string",  // string, optional, Name of the field. For example, Name of External Platform.
      "version": "string"  // string, optional, Version of the field. For example, Version of External Platform.
    },
    "merchantDevice": {
      "os": "string",  // string, optional, Operating system running on the merchant device.
      "osVersion": "string",  // string, optional, Version of the operating system on the merchant device.
      "reference": "string"  // string, optional, Merchant device reference.
    },
    "shopperInteractionDevice": {
      "locale": "string",  // string, optional, Locale on the shopper interaction device.
      "os": "string",  // string, optional, Operating system running on the shopper interaction device.
      "osVersion": "string"  // string, optional, Version of the operating system on the shopper interaction device.
    }
  },
  "capturePspReference": "string",  // string, optional, This is only available for PayPal refunds. The [`pspReference`](https://docs.adyen.com/api-explorer/Checkout/latest/post/payments#responses-200-pspReference) of the specific capture to refund.
  "enhancedSchemeData": {
    "airline": {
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
    },
    "carRental": {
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
    },
    "healthcare": {
      "dentalValue": 0,  // integer (int64), optional, The dental amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000
      "otherMedicalValue": 0,  // integer (int64), optional, The other medical amount not covered by the specific categories, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000
      "prescriptionValue": 0,  // integer (int64), optional, The prescription/Rx amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000
      "totalHealthcareValue": 0,  // integer (int64), required, The total healthcare amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000
      "visionPrescriptionValue": 0  // integer (int64), optional, The vision/optical prescription amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000
    },
    "levelTwoThree": {
      "customerReferenceNumber": "string",  // string, optional, The reference number to identify the customer and their order. \* Format: ASCII \* Max length: 25 characters \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `enhancedSchemeData.customerReference`
      "destination": {
        "countryCode": "string",  // string, optional, The two-letter [ISO 3166-1 alpha-2](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2) or three-letter [ISO 3166-1 alpha-3 country code](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-3) for the destination address. \* Encoding: ASCII \* Min length: 2 characters \* Max length: 3 characters \* **additionalData key:** `enhancedSchemeData.destinationCountryCode`
        "postalCode": "string",  // string, optional, The postal code of the destination address. \* Encoding: ASCII \* Max length: 10 characters \* Must not start with a space. \* For the US, it must be in five or nine digits format. For example, 10001 or 10001-0000. \* For Canada, it must be in 6 digits format. For example, M4B 1G5. \* **additionalData key:** `enhancedSchemeData.destinationPostalCode`
        "stateOrProvince": "string"  // string, optional, The state or province code of the destination address. \* Encoding: ASCII \* Max length: 3 characters \* Must not start with a space. \* **additionalData key:** `enhancedSchemeData.destinationStateProvinceCode`
      },
      "dutyAmount": 0,  // integer (int64), optional, The duty tax amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000 \* **additionalData key:** `enhancedSchemeData.dutyAmount`
      "freightAmount": 0,  // integer (int64), optional, The shipping amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000 \* **additionalData key:** `enhancedSchemeData.freightAmount`
      "itemDetailLines": [  // array of ItemDetailLine, optional
        {
          "commodityCode": "string",  // string, optional, The code that identifies the item in a standardized commodity coding scheme. There are different commodity coding schemes: \* [UNSPSC commodity codes](https://www.ungm.org/public/unspsc) \* [HS commodity codes](https://www.wcoomd.org/en/topics/nomenclature/overview.aspx) \* [NAICS commodity codes](https://www.census.gov/naics/) \* [NAPCS commodity codes](https://www.census.gov/naics/napcs/)   \* Encoding: ASCII \* Max length: 12 characters \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `enhancedSchemeData.itemDetailLine[N].commodityCode`
          "description": "string",  // string, optional, A description of the item, that provides details about the purchase.  For Visa transactions with level 3 ESD, the description must not be the same or very similar to your merchant name, or, consist only of common words like "product", or "service". \* Encoding: ASCII \* Max length: 26 characters \* Must not be a single character. \* Must not be blank. \* Must not be all special characters. \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `enhancedSchemeData.itemDetailLine[N].description`
          "discountAmount": 0,  // integer (int64), optional, The discount amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000 \* **additionalData key:** `enhancedSchemeData.itemDetailLine[N].discountAmount`
          "productCode": "string",  // string, optional, The product code. Must be a unique product code associated with the item or service. This can be your unique code for the item, or the manufacturer's product code.  \* Encoding: ASCII. \* Max length: 12 characters \* **additionalData key:** `enhancedSchemeData.itemDetailLine[N].productCode`
          "quantity": 0,  // integer (int64), optional, The number of items. Must be an integer greater than zero. \* Encoding: Numeric \* Max value: 9999 \* **additionalData key:** `enhancedSchemeData.itemDetailLine[N].quantity`
          "totalAmount": 0,  // integer (int64), optional, The total amount for the line item, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000  See [Amount requirements for level 2/3 ESD](https://docs.adyen.com//payment-methods/cards/enhanced-scheme-data/l2-l3#amount-requirements) to learn more about how to calculate the line item total. \* **additionalData key:** `enhancedSchemeData.itemDetailLine[N].totalAmount`
          "unitOfMeasure": "string",  // string, optional, The unit of measurement for an item. \* Encoding: ASCII \* Max length: 3 characters \* **additionalData key:** `enhancedSchemeData.itemDetailLine[N].unitOfMeasure`
          "unitPrice": 0  // integer (int64), optional, The unit price, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000 \* **additionalData key:** `enhancedSchemeData.itemDetailLine[N].unitPrice`
        }
      ],
      "orderDate": "string",  // string, format: date, optional, The date of the order. \* Min Length: 10 characters \* Max Length: 10 characters \* Format [ISO 8601](https://www.w3.org/TR/NOTE-datetime): yyyy-MM-dd \* **additionalData key:** `enhancedSchemeData.orderDate`
      "shipFromPostalCode": "string",  // string, optional, The postal code of the address where the item is shipped from. \* Encoding: ASCII \* Max length: 10 characters \* For the US, it must be in five or nine digits format. For example, 10001 or 10001-0000. \* For Canada, it must be in 6 digits format. For example, M4B 1G5. \* **additionalData key:** `enhancedSchemeData.shipFromPostalCode`
      "totalTaxAmount": 0  // integer (int64), optional, The amount of state or provincial [tax included in the total transaction amount](https://docs.adyen.com/payment-methods/cards/enhanced-scheme-data/l2-l3#requirements-to-send-level-2-3-esd), in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000 \* For L2 data: must not be all zeroes.  \* For L3 data: can be zero. \* **additionalData key:** `enhancedSchemeData.totalTaxAmount`
    },
    "lodging": {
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
    },
    "temporaryServices": {
      "employeeName": "string",  // string, optional, The name or ID of the person working in a temporary capacity. \* Format: ASCII \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `enhancedSchemeData.employeeName`
      "endDate": "string",  // string, format: date, optional, The billing period end date. \* Format [ISO 8601](https://www.w3.org/TR/NOTE-datetime): yyyy-MM-dd \* **additionalData key:** `enhancedSchemeData.tempWeekEnding`
      "hourRate": 0,  // integer (int32), optional, The hourly rate for the temporary services, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000 \* **additionalData key:** `enhancedSchemeData.regularHoursRate`
      "hoursWorked": 0,  // integer (int32), optional, The number of hours worked during the billing period. \* Format: Numeric \* **additionalData key:** `enhancedSchemeData.regularHoursWorked`
      "jobDescription": "string",  // string, optional, The job description of the person working in a temporary capacity. \* Format: ASCII \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `enhancedSchemeData.jobDescription`
      "serviceRequestor": "string",  // string, optional, The name of the person requesting the temporary services. \* Format: ASCII \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `enhancedSchemeData.requestName`
      "startDate": "string"  // string, format: date, optional, The billing period start date. \* Format [ISO 8601](https://www.w3.org/TR/NOTE-datetime): yyyy-MM-dd \* **additionalData key:** `enhancedSchemeData.tempStartDate`
    }
  },
  "lineItems": [  // array of LineItem, optional
    {
      "amountExcludingTax": 0,  // integer (int64), optional, Item amount excluding the tax, in [minor units](https://docs.adyen.com/development-resources/currency-codes/#minor-units).
      "amountIncludingTax": 0,  // integer (int64), optional, Item amount including the tax, in [minor units](https://docs.adyen.com/development-resources/currency-codes/#minor-units).
      "brand": "string",  // string, optional, Brand of the item.
      "color": "string",  // string, optional, Color of the item.
      "description": "string",  // string, optional, maxLength: 10000, Description of the line item.
      "id": "string",  // string, optional, ID of the line item.
      "imageUrl": "string",  // string, optional, Link to the picture of the purchased item.
      "itemCategory": "string",  // string, optional, Item category, used by the payment methods PayPal and Ratepay.
      "manufacturer": "string",  // string, optional, Manufacturer of the item.
      "marketplaceSellerId": "string",  // string, optional, Marketplace seller id.
      "productUrl": "string",  // string, optional, Link to the purchased item.
      "quantity": 0,  // integer (int64), optional, Number of items.
      "receiverEmail": "string",  // string, optional, Email associated with the given product in the basket (usually in electronic gift cards).
      "returnShippingCompany": "string",  // string, optional, Shipping company handling the return of the item.
      "returnTrackingNumber": "string",  // string, optional, Tracking number for the return of the item.
      "returnTrackingUri": "string",  // string, optional, Tracking URI for the return of the item.
      "riskCategory": "string",  // string, optional, An optional, free-text category for the item to be used in the risk evaluation. When provided, Protect uses this value to evaluate custom risk rules.
      "shippingCompany": "string",  // string, optional, Shipping company handling the delivery of the item.
      "shippingMethod": "string",  // string, optional, Shipping method used to deliver the item.
      "size": "string",  // string, optional, Size of the item.
      "sku": "string",  // string, optional, Stock keeping unit.
      "taxAmount": 0,  // integer (int64), optional, Tax amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes/#minor-units).
      "taxPercentage": 0,  // integer (int64), optional, Tax percentage, represented as a [basis point](https://en.wikipedia.org/wiki/Basis_point) integer. For example: \- **530** for 5.3% (five point three percent)  \- **2100** for 21% (twenty-one percent)
      "trackingNumber": "string",  // string, optional, Tracking number for the delivery of the item.
      "trackingUri": "string",  // string, optional, Tracking URI for the delivery of the item.
      "upc": "string"  // string, optional, Universal Product Code.
    }
  ],
  "merchantAccount": "string",  // string, required, The merchant account that is used to process the payment.
  "merchantRefundReason": "FRAUD",  // string, optional, enum: "FRAUD", "CUSTOMER REQUEST", "RETURN", "DUPLICATE", "OTHER", The reason for the refund request.  Possible values:  \* **FRAUD**  \* **CUSTOMER REQUEST**  \* **RETURN**  \* **DUPLICATE**  \* **OTHER**
  "reference": "string",  // string, optional, Your reference for the refund request. Maximum length: 80 characters.
  "splits": [  // array of Split, optional
    {
      "account": "string",  // string, optional, The unique identifier of the account to which the split amount is booked. Required if `type` is **MarketPlace** or **BalanceAccount**.  \* [Classic Platforms integration](https://docs.adyen.com/classic-platforms): The [`accountCode`](https://docs.adyen.com/api-explorer/Account/latest/post/updateAccount#request-accountCode) of the account to which the split amount is booked. \* [Balance Platform](https://docs.adyen.com/adyen-for-platforms-model): The [`balanceAccountId`](https://docs.adyen.com/api-explorer/balanceplatform/latest/get/balanceAccounts/_id_#path-id) of the account to which the split amount is booked.
      "amount": {
        "currency": "string",  // string, optional, minLength: 3, maxLength: 3, The three-character [ISO currency code](https://docs.adyen.com/development-resources/currency-codes). By default, this is the original payment currency.
        "value": 0  // integer (int64), required, The value of the split amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes).
      },
      "description": "string",  // string, optional, Your description for the split item.
      "reference": "string",  // string, optional, Your unique reference for the part of the payment booked to the specified `account`.  This is required if `type` is **MarketPlace** ([Classic Platforms integration](https://docs.adyen.com/classic-platforms)) or **BalanceAccount** ([Balance Platform](https://docs.adyen.com/adyen-for-platforms-model)).  For the other types, we also recommend providing a **unique** reference so you can reconcile the split and the associated payment in the transaction overview and in the reports.
      "type": "AcquiringFees"  // string, required, enum: "AcquiringFees", "AdyenCommission", "AdyenFees", "AdyenMarkup", "BalanceAccount", "Commission", "Default", "Interchange", "MarketPlace", "PaymentFee", "Remainder", "SchemeFee", "Surcharge", "Tip", "TopUp", "VAT", The part of the payment you want to book to the specified `account`.  Possible values for the [Balance Platform](https://docs.adyen.com/adyen-for-platforms-model): \* **BalanceAccount**: Books part of the payment (specified in `amount`) to the specified `account`. \* Transaction fees types that you can book to the specified `account`: \* **AcquiringFees**: The aggregated amount of the interchange and scheme fees. \* **PaymentFee**: The aggregated amount of all transaction fees. \* **AdyenFees**: The aggregated amount of Adyen's commission and markup fees. \* **AdyenCommission**: The transaction fees due to Adyen under [blended rates](https://www.adyen.com/knowledge-hub/interchange-fees-explained). \* **AdyenMarkup**: The transaction fees due to Adyen under [Interchange ++ pricing](https://www.adyen.com/knowledge-hub/interchange-fees-explained). \* **Interchange**: The fees paid to the issuer for each payment made with the card network. \* **SchemeFee**: The fees paid to the card scheme for using their network.  \* **Commission**: Your platform's commission on the payment (specified in `amount`), booked to your liable balance account. \* **Remainder**: The amount left over after a currency conversion, booked to the specified `account`. \* **Surcharge**: The payment acceptance fee imposed by the card scheme or debit network provider, paid by your user's customer. \* **TopUp**: Allows you and your users to top up balance accounts using direct debit, card payments, or other payment methods. \* **VAT**: The value-added tax charged on the payment, booked to your platforms liable balance account. \* **Default**: In very specific use cases, allows you to book the specified `amount` to the specified `account`. For more information, contact Adyen support.  Possible values for the [Classic Platforms integration](https://docs.adyen.com/classic-platforms): **Commission**, **Default**, **MarketPlace**, **PaymentFee**, **VAT**.
    }
  ],
  "store": "string"  // string, optional, The online store or [physical store](https://docs.adyen.com/point-of-sale/design-your-integration/determine-account-structure/#create-stores) that is processing the refund. This must be the same as the store name configured in your Customer Area.  Otherwise, you get an error and the refund fails.
}
```

## Response 201

**Response Content-Type:** `application/json`

Created - the request has been fulfilled and has resulted in one or more new
resources being created.

### Response Headers (201)

| Header | Type | Description |
| --- | --- | --- |
| `Idempotency-Key` | string | The idempotency key used for processing the request. Present if the key was provided in the request. |

```jsonc
{
  "amount": {
    "currency": "string",  // string, required, minLength: 3, maxLength: 3, The three-character [ISO currency code](https://docs.adyen.com/development-resources/currency-codes#currency-codes) of the amount.
    "value": 0  // integer (int64), required, The numeric value of the amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes#minor-units).
  },
  "capturePspReference": "string",  // string, optional, This is only available for PayPal refunds. The [`pspReference`](https://docs.adyen.com/api-explorer/Checkout/latest/post/payments#responses-200-pspReference) of the specific capture to refund.
  "lineItems": [  // array of LineItem, optional
    {
      "amountExcludingTax": 0,  // integer (int64), optional, Item amount excluding the tax, in [minor units](https://docs.adyen.com/development-resources/currency-codes/#minor-units).
      "amountIncludingTax": 0,  // integer (int64), optional, Item amount including the tax, in [minor units](https://docs.adyen.com/development-resources/currency-codes/#minor-units).
      "brand": "string",  // string, optional, Brand of the item.
      "color": "string",  // string, optional, Color of the item.
      "description": "string",  // string, optional, maxLength: 10000, Description of the line item.
      "id": "string",  // string, optional, ID of the line item.
      "imageUrl": "string",  // string, optional, Link to the picture of the purchased item.
      "itemCategory": "string",  // string, optional, Item category, used by the payment methods PayPal and Ratepay.
      "manufacturer": "string",  // string, optional, Manufacturer of the item.
      "marketplaceSellerId": "string",  // string, optional, Marketplace seller id.
      "productUrl": "string",  // string, optional, Link to the purchased item.
      "quantity": 0,  // integer (int64), optional, Number of items.
      "receiverEmail": "string",  // string, optional, Email associated with the given product in the basket (usually in electronic gift cards).
      "returnShippingCompany": "string",  // string, optional, Shipping company handling the return of the item.
      "returnTrackingNumber": "string",  // string, optional, Tracking number for the return of the item.
      "returnTrackingUri": "string",  // string, optional, Tracking URI for the return of the item.
      "riskCategory": "string",  // string, optional, An optional, free-text category for the item to be used in the risk evaluation. When provided, Protect uses this value to evaluate custom risk rules.
      "shippingCompany": "string",  // string, optional, Shipping company handling the delivery of the item.
      "shippingMethod": "string",  // string, optional, Shipping method used to deliver the item.
      "size": "string",  // string, optional, Size of the item.
      "sku": "string",  // string, optional, Stock keeping unit.
      "taxAmount": 0,  // integer (int64), optional, Tax amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes/#minor-units).
      "taxPercentage": 0,  // integer (int64), optional, Tax percentage, represented as a [basis point](https://en.wikipedia.org/wiki/Basis_point) integer. For example: \- **530** for 5.3% (five point three percent)  \- **2100** for 21% (twenty-one percent)
      "trackingNumber": "string",  // string, optional, Tracking number for the delivery of the item.
      "trackingUri": "string",  // string, optional, Tracking URI for the delivery of the item.
      "upc": "string"  // string, optional, Universal Product Code.
    }
  ],
  "merchantAccount": "string",  // string, required, The merchant account that is used to process the payment.
  "merchantRefundReason": "FRAUD",  // string, optional, enum: "FRAUD", "CUSTOMER REQUEST", "RETURN", "DUPLICATE", "OTHER", Your reason for the refund request.
  "paymentPspReference": "string",  // string, required, The [`pspReference`](https://docs.adyen.com/api-explorer/Checkout/latest/post/payments#responses-200-pspReference) of the payment to refund.
  "pspReference": "string",  // string, required, Adyen's 16-character reference associated with the refund request.
  "reference": "string",  // string, optional, Your reference for the refund request.
  "splits": [  // array of Split, optional
    {
      "account": "string",  // string, optional, The unique identifier of the account to which the split amount is booked. Required if `type` is **MarketPlace** or **BalanceAccount**.  \* [Classic Platforms integration](https://docs.adyen.com/classic-platforms): The [`accountCode`](https://docs.adyen.com/api-explorer/Account/latest/post/updateAccount#request-accountCode) of the account to which the split amount is booked. \* [Balance Platform](https://docs.adyen.com/adyen-for-platforms-model): The [`balanceAccountId`](https://docs.adyen.com/api-explorer/balanceplatform/latest/get/balanceAccounts/_id_#path-id) of the account to which the split amount is booked.
      "amount": {
        "currency": "string",  // string, optional, minLength: 3, maxLength: 3, The three-character [ISO currency code](https://docs.adyen.com/development-resources/currency-codes). By default, this is the original payment currency.
        "value": 0  // integer (int64), required, The value of the split amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes).
      },
      "description": "string",  // string, optional, Your description for the split item.
      "reference": "string",  // string, optional, Your unique reference for the part of the payment booked to the specified `account`.  This is required if `type` is **MarketPlace** ([Classic Platforms integration](https://docs.adyen.com/classic-platforms)) or **BalanceAccount** ([Balance Platform](https://docs.adyen.com/adyen-for-platforms-model)).  For the other types, we also recommend providing a **unique** reference so you can reconcile the split and the associated payment in the transaction overview and in the reports.
      "type": "AcquiringFees"  // string, required, enum: "AcquiringFees", "AdyenCommission", "AdyenFees", "AdyenMarkup", "BalanceAccount", "Commission", "Default", "Interchange", "MarketPlace", "PaymentFee", "Remainder", "SchemeFee", "Surcharge", "Tip", "TopUp", "VAT", The part of the payment you want to book to the specified `account`.  Possible values for the [Balance Platform](https://docs.adyen.com/adyen-for-platforms-model): \* **BalanceAccount**: Books part of the payment (specified in `amount`) to the specified `account`. \* Transaction fees types that you can book to the specified `account`: \* **AcquiringFees**: The aggregated amount of the interchange and scheme fees. \* **PaymentFee**: The aggregated amount of all transaction fees. \* **AdyenFees**: The aggregated amount of Adyen's commission and markup fees. \* **AdyenCommission**: The transaction fees due to Adyen under [blended rates](https://www.adyen.com/knowledge-hub/interchange-fees-explained). \* **AdyenMarkup**: The transaction fees due to Adyen under [Interchange ++ pricing](https://www.adyen.com/knowledge-hub/interchange-fees-explained). \* **Interchange**: The fees paid to the issuer for each payment made with the card network. \* **SchemeFee**: The fees paid to the card scheme for using their network.  \* **Commission**: Your platform's commission on the payment (specified in `amount`), booked to your liable balance account. \* **Remainder**: The amount left over after a currency conversion, booked to the specified `account`. \* **Surcharge**: The payment acceptance fee imposed by the card scheme or debit network provider, paid by your user's customer. \* **TopUp**: Allows you and your users to top up balance accounts using direct debit, card payments, or other payment methods. \* **VAT**: The value-added tax charged on the payment, booked to your platforms liable balance account. \* **Default**: In very specific use cases, allows you to book the specified `amount` to the specified `account`. For more information, contact Adyen support.  Possible values for the [Classic Platforms integration](https://docs.adyen.com/classic-platforms): **Commission**, **Default**, **MarketPlace**, **PaymentFee**, **VAT**.
    }
  ],
  "status": "received",  // string, required, enum: "received", The status of your request. This will always have the value **received**.
  "store": "string"  // string, optional, The online store or [physical store](https://docs.adyen.com/point-of-sale/design-your-integration/determine-account-structure/#create-stores) that is processing the refund. This must be the same as the store name configured in your Customer Area.  Otherwise, you get an error and the refund fails.
}
```

## Response 400

**Response Content-Type:** `application/json`

Bad Request - a problem reading or understanding the request.

See [ServiceError](../../schemas/service-error.md)

## Response 401

**Response Content-Type:** `application/json`

Unauthorized - authentication required.

See [ServiceError](../../schemas/service-error.md)

## Response 403

**Response Content-Type:** `application/json`

Forbidden - insufficient permissions to process the request.

See [ServiceError](../../schemas/service-error.md)

## Response 422

**Response Content-Type:** `application/json`

Unprocessable Entity - a request validation error.

### Response Headers (422)

| Header | Type | Description |
| --- | --- | --- |
| `Idempotency-Key` | string | The idempotency key used for processing the request. Present if the key was provided in the request. |

See [ServiceError](../../schemas/service-error.md)

## Response 500

**Response Content-Type:** `application/json`

Internal Server Error - the server could not process the request.

See [ServiceError](../../schemas/service-error.md)
