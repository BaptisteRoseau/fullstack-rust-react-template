# crypto

Pay With Crypto details response object.

```jsonc
{
  "country_code": "string",  // string, optional
  "name": {
    "prefix": "string",  // string, optional, minLength: 1, maxLength: 140, pattern: "^[\S\s]*$", The prefix, or title, to the account holder's name.
    "given_name": "string",  // string, required, minLength: 1, maxLength: 140, pattern: "^[\S\s]*$", When the account holder is a person, the account holder's given, or first, name.
    "surname": "string",  // string, required, minLength: 1, maxLength: 140, pattern: "^[\S\s]*$", When the account holder is a person, the account holder's surname or family name. Also known as the last name. Required when the account holder is a person. Use also to store multiple surnames including the matronymic, or mother's, surname.
    "middle_name": "string"  // string, optional, minLength: 1, maxLength: 140, pattern: "^[\S\s]*$", When the account holder is a person, the account holder's middle name. Use also to store multiple middle names including the patronymic, or father's, middle name.
  },
  "experience_context": {
    "brand_name": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^.*$", The label that overrides the business name in the PayPal account on the PayPal site. The pattern is defined by an external party and supports Unicode.
    "locale": "string",  // string, optional
    "shipping_preference": "GET_FROM_FILE",  // string, optional, enum: "GET_FROM_FILE", "NO_SHIPPING", "SET_PROVIDED_ADDRESS", The location from which the shipping address is derived.
    "return_url": "string",  // string, optional
    "cancel_url": "string"  // string, optional
  }
}
```
