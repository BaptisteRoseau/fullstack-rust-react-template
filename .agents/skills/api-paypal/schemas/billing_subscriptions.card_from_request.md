# billing_subscriptions.card_from_request

Representation of card details as received in the request.

```jsonc
{
  "expiry": "string",  // string, optional, minLength: 7, maxLength: 7, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])$", The year and month, in ISO-8601 `YYYY-MM` date format. See [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6).
  "last_digits": "string"  // string, optional, minLength: 2, maxLength: 4, pattern: "[0-9]{2,}", The last digits of the payment card.
}
```
