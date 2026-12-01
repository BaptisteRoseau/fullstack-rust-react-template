# reporting_transactions.name

The name of the party.

```jsonc
{
  "prefix": "string",  // string, optional, maxLength: 140, The prefix, or title, to the party's name.
  "given_name": "string",  // string, optional, maxLength: 140, When the party is a person, the party's given, or first, name.
  "surname": "string",  // string, optional, maxLength: 140, When the party is a person, the party's surname or family name. Also known as the last name. Required when the party is a person. Use also to store multiple surnames including the matronymic, or mother's, surname.
  "middle_name": "string",  // string, optional, maxLength: 140, When the party is a person, the party's middle name. Use also to store multiple middle names including the patronymic, or father's, middle name.
  "suffix": "string",  // string, optional, maxLength: 140, The suffix for the party's name.
  "alternate_full_name": "string",  // string, optional, maxLength: 300, DEPRECATED. The party's alternate name. Can be a business name, nickname, or any other name that cannot be split into first, last name. Required when the party is a business.
  "full_name": "string"  // string, optional, maxLength: 300, When the party is a person, the party's full name.
}
```
