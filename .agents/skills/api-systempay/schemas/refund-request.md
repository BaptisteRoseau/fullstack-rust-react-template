# RefundRequest

refund a transaction

```jsonc
{
  "uuid": "string",  // string, required, minLength: 32, maxLength: 32, transaction uuid
  "amount": 0,  // integer, optional, min: 1, minLength: 1, maxLength: 12, amount to refund. should be an integer (1234 for 12.34 euro)
  "currency": "string",  // string, format: currency, optional, minLength: 3, maxLength: 3, currency in ISO 4217 uppercase format. (EUR for euro, ...)
  "mid": "string",  // string, optional, maxLength: 128, merchant identification number
  "comment": "string",  // string, optional, maxLength: 255, comment visible in the transaction history in the Back Office
  "transactionOptions": {
    "cardOptions": {
      "manualValidation": "YES",  // string, optional, maxLength: 3, enum: "YES", "NO", card validation mode. NO by default
      "captureDelay": 0  // integer, optional, min: 0, maxLength: 3, delay to apply to a capture date
    }
  }
}
```
