# FundOrigin

```jsonc
{
  "billingAddress": {
    "city": "string",  // string, required, maxLength: 3000, The name of the city. Maximum length: 3000 characters.
    "country": "string",  // string, required, The two-character ISO-3166-1 alpha-2 country code. For example, **US**. \> If you don't know the country or are not collecting the country from the shopper, provide `country` as `ZZ`.
    "houseNumberOrName": "string",  // string, required, maxLength: 3000, The number or name of the house. Maximum length: 3000 characters.
    "postalCode": "string",  // string, required, A maximum of five digits for an address in the US, or a maximum of ten characters for an address in all other countries.
    "stateOrProvince": "string",  // string, optional, The two-character ISO 3166-2 state or province code. For example, **CA** in the US or **ON** in Canada. \> Required for the US and Canada.
    "street": "string"  // string, required, maxLength: 3000, The name of the street. Maximum length: 3000 characters. \> The house number should not be included in this field; it should be separately provided via `houseNumberOrName`.
  },
  "shopperEmail": "string",  // string, optional, The email address of the person funding the money.
  "shopperName": {
    "firstName": "string",  // string, required, maxLength: 80, The first name.
    "lastName": "string"  // string, required, maxLength: 80, The last name.
  },
  "telephoneNumber": "string",  // string, optional, The phone number of the person funding the money.
  "walletIdentifier": "string"  // string, optional, The unique identifier of the wallet where the funds are coming from.
}
```
