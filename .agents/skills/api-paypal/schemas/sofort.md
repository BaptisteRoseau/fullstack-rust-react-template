# sofort

Information used to pay using Sofort.

```jsonc
{
  "name": "string",  // string, optional
  "country_code": "string",  // string, optional
  "bic": "string",  // string, optional
  "iban_last_chars": "string"  // string, optional, minLength: 4, maxLength: 34, pattern: "^.*[a-zA-Z0-9]{4}.*$", The last characters of the IBAN used to pay.
}
```
