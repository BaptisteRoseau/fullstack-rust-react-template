# crypto_account_holder_name

Crypto account holder name.

```jsonc
{
  "prefix": "string",  // string, optional, minLength: 1, maxLength: 140, pattern: "^[\S\s]*$", The prefix, or title, to the account holder's name.
  "given_name": "string",  // string, required, minLength: 1, maxLength: 140, pattern: "^[\S\s]*$", When the account holder is a person, the account holder's given, or first, name.
  "surname": "string",  // string, required, minLength: 1, maxLength: 140, pattern: "^[\S\s]*$", When the account holder is a person, the account holder's surname or family name. Also known as the last name. Required when the account holder is a person. Use also to store multiple surnames including the matronymic, or mother's, surname.
  "middle_name": "string"  // string, optional, minLength: 1, maxLength: 140, pattern: "^[\S\s]*$", When the account holder is a person, the account holder's middle name. Use also to store multiple middle names including the patronymic, or father's, middle name.
}
```
