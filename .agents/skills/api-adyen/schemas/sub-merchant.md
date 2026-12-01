# SubMerchant

```jsonc
{
  "city": "string",  // string, optional, The city of the sub-merchant's address. \* Format: Alphanumeric \* Maximum length: 13 characters
  "country": "string",  // string, optional, The three-letter country code of the sub-merchant's address. For example, **BRA** for Brazil.  \* Format: [ISO 3166-1 alpha-3](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-3) \* Fixed length: 3 characters
  "mcc": "string",  // string, optional, The sub-merchant's 4-digit Merchant Category Code (MCC).  \* Format: Numeric \* Fixed length: 4 digits
  "name": "string",  // string, optional, The name of the sub-merchant. Based on scheme specifications, this value will overwrite the shopper statement  that will appear in the card statement. \* Format: Alphanumeric \* Maximum length: 22 characters
  "taxId": "string"  // string, optional, The tax ID of the sub-merchant. \* Format: Numeric \* Fixed length: 11 digits for the CPF or 14 digits for the CNPJ
}
```
