# TravelAgency

```jsonc
{
  "code": "string",  // string, optional, The unique identifier from IATA or ARC for the travel agency that issues the ticket. \* Encoding: ASCII \* minLength: 1 character \* maxLength: 8 characters \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `airline.travel_agency_code`
  "name": "string"  // string, optional, The name of the travel agency.  \* Encoding: ASCII \* minLength: 1 character \* maxLength: 25 characters \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `airline.travel_agency_name`
}
```
