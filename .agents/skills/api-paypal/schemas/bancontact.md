# bancontact

Information used to pay Bancontact.

```jsonc
{
  "name": "string",  // string, optional
  "country_code": "string",  // string, optional
  "bic": "string",  // string, optional
  "iban_last_chars": "string",  // string, optional, minLength: 4, maxLength: 34, pattern: "^.*[a-zA-Z0-9]{4}.*$", The last characters of the IBAN used to pay.
  "card_last_digits": "string"  // string, optional, minLength: 4, maxLength: 4, pattern: "^[0-9]{4}$", The last digits of the card used to fund the Bancontact payment.
}
```
