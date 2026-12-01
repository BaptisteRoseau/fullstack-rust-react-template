# card_from_request

Representation of card details as received in the request.

```jsonc
{
  "expiry": "string",  // string, optional
  "last_digits": "string"  // string, optional, minLength: 2, maxLength: 4, pattern: "^.*[0-9]{2,}.*$", The last digits of the payment card.
}
```
