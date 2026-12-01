# WalletGetRequest

Get a customer wallet

```jsonc
{
  "customerReference": "string",  // string, required, maxLength: 63, customer merchant reference  (identified by the merchant)
  "tokenStatus": "ALL"  // string, optional, minLength: 3, maxLength: 9, enum: "ALL", "ACTIVE", "EXPIRED", "CANCELLED", customer wallet's tokens status to search
}
```
