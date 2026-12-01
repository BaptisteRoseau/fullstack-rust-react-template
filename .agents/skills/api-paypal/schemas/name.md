# name

The name of the party.

```jsonc
{
  "prefix": "string",  // string, optional, minLength: 0, maxLength: 140, pattern: "^[\S\s]*$", The prefix, or title, to the party's name.
  "given_name": "string",  // string, optional, minLength: 0, maxLength: 140, pattern: "^[\S\s]*$", When the party is a person, the party's given, or first, name.
  "surname": "string",  // string, optional, minLength: 0, maxLength: 140, pattern: "^[\S\s]*$", When the party is a person, the party's surname or family name. Also known as the last name. Required when the party is a person. Use also to store multiple surnames including the matronymic, or mother's, surname.
  "middle_name": "string",  // string, optional, minLength: 0, maxLength: 140, pattern: "^[\S\s]*$", When the party is a person, the party's middle name. Use also to store multiple middle names including the patronymic, or father's, middle name.
  "suffix": "string",  // string, optional, minLength: 0, maxLength: 140, pattern: "^[\S\s]*$", The suffix for the party's name.
  "full_name": "string"  // string, optional, minLength: 0, maxLength: 300, pattern: "^[\S\s]*$", When the party is a person, the party's full name.
}
```
