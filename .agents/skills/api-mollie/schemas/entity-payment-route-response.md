# entity-payment-route-response

```jsonc
{
  "resource": "route",  // string, required, Indicates the response contains a route object. Will always contain the string `route` for this endpoint.
  "id": "string",  // string, required, The identifier uniquely referring to this route. Mollie will always refer to the route by this ID. Example: `rt_5B8cwPMGnU6qLbRvo7qEZo`.
  "mode": "live",  // string, required, enum: "live", "test", Whether this entity was created in live mode or in test mode.
  "amount": {
    "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
    "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
  },
  "destination": {
    "type": "organization",  // string, required, enum: "organization", The type of destination. Currently only the destination type `organization` is supported.
    "organizationId": "org_1234567"  // string, required, pattern: "^org_.+$"
  },
  "createdAt": "2024-12-12T10:00:00+00:00",  // string, required, The date and time when the route was created. The date is given in ISO 8601 format.
  "releaseDate": "2024-12-12",  // array[string, null], optional, Optionally, schedule this portion of the payment to be transferred to its destination on a later date. The date must be given in `YYYY-MM-DD` format.  If no date is given, the funds become available to the connected merchant as soon as the payment succeeds.
  "_links": {
    "self": {
      "href": "https://...",  // string, required, The actual URL string.
      "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
    },
    "payment": {
      "href": "https://...",  // string, required, The actual URL string.
      "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
    }
  }
}
```
