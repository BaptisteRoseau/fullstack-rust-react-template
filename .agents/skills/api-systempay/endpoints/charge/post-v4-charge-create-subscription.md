# POST /V4/Charge/CreateSubscription

| | |
| --- | --- |
| **Method** | `POST` |
| **URL** | `/V4/Charge/CreateSubscription` |
| **Full URL** | `https://api.systempay.fr/api-payment/V4/Charge/CreateSubscription` |
| **Auth** | basicAuth |
| **Request Content-Type** | `application/json` |

## Input

### Payload

```jsonc
{
  "amount": 0,  // integer, required, min: 0, minLength: 1, maxLength: 12, amount. should be a positive integer (1234 for 12.34 euro)
  "currency": "string",  // string, format: currency, required, minLength: 3, maxLength: 3, currency in ISO 4217 uppercase format. (EUR for euro, ...)
  "initialAmount": 0,  // integer, optional, min: 0, minLength: 1, maxLength: 12, Amount of the first installments (in the smallest currency unit) if different from amount attribute
  "initialAmountNumber": 0,  // integer, optional, min: 0, minLength: 1, maxLength: 3, Installment number applied to initialAmount
  "effectDate": "string",  // string, format: date-time, required, minLength: 25, maxLength: 25, When the subscription starts
  "rrule": "string",  // string, required, maxLength: 255, Description of the subscription rule.
  "paymentMethodToken": "string",  // string, required, minLength: 1, maxLength: 50, previously captured payment method token
  "orderId": "string",  // string, optional, maxLength: 64, order reference defined by the merchant
  "metadata": null,  // object, optional, maxLength: 16000, key/value custom metadata defined by the merchant
  "comment": "string",  // string, optional, maxLength: 255, comment visible in the transaction history in the Back Office
  "description": "string",  // string, optional, maxLength: 255, comment visible in the transaction history in the Back Office
  "transactionOptions": {
    "cardOptions": {
      "paymentSource": "EC",  // string, optional, maxLength: 5, enum: "EC", "MOTO", "CC", "OTHER", "MAIL_ORDER", "TELEPHONE_ORDER", Transaction source
      "mid": "string",  // string, optional, maxLength: 128, merchant identification number
      "mids": null,  // object, optional, Force the MID by network to use for the transaction
      "manualValidation": "YES",  // string, optional, maxLength: 3, enum: "YES", "NO", card validation mode. NO by default
      "captureDelay": 0,  // integer, optional, min: 0, maxLength: 3, delay to apply to a capture date
      "firstInstallmentDelay": 0,  // integer, optional, min: 0, maxLength: 2, delay to apply to the first installment in months
      "installmentNumber": 0,  // integer, optional, min: 0, maxLength: 2, quantity of installments to apply
      "retry": 0,  // integer, optional, min: 0, maxLength: 1, retries allowed on the payment form, default 3
      "debitCreditSelector": "DEBIT",  // string, optional, minLength: 4, maxLength: 5, enum: "DEBIT", "CREDIT", Use card as debit or credit card
      "initiatedTransactionIndicator": "M101",  // string, optional, minLength: 4, maxLength: 4, enum: "M101", "M102", "M103", "M104", "C101", "C102", "C103", "C104", initiated transaction indicator
      "restrictedInstallments": [  // array of object, optional
        null
      ],
      "initialIssuerTransactionIdentifier": "string"  // string, optional, initial issuer transaction identifier
    },
    "installmentOptions": [  // array of object, optional
      {
        "firstAmount": 0,  // integer, optional, min: 1, minLength: 1, maxLength: 12, amount of the first installment. should be a positive integer (1234 for 12.34 euro)
        "count": 0,  // integer, optional, min: 2, minLength: 1, maxLength: 3, quantity of installments
        "period": 0,  // integer, optional, min: 1, minLength: 1, maxLength: 4, period between each installments
        "schedules": [  // array of object, optional
          {
            "amount": 0,  // integer, optional, min: 1, minLength: 1, maxLength: 12, amount of the installment. should be a positive integer (1234 for 12.34 euro)
            "date": "string",  // string, format: date-time, optional, minLength: 25, maxLength: 25, creation date-time
            "delayAfterFirstPayment": 0  // integer, optional, min: 1, maxLength: 4, delay to apply to the installment after the first payment in days
          }
        ]
      }
    ]
  }
}
```

## Response 200

**Response Content-Type:** `application/json`

Always HTTP 200. Check `status`: SUCCESS or ERROR. On ERROR, `answer` holds
errorCode and errorMessage.

```jsonc
{
  "status": "SUCCESS",  // string, optional, enum: "SUCCESS", "ERROR"
  "answer": {
    "subscriptionId": "string",  // string, required, maxLength: 64, subscription reference defined by the merchant
    "rrule": "string",  // string, optional, maxLength: 255, Description of the subscription rule.
    "amount": 0,  // integer, optional, min: 0, minLength: 1, maxLength: 12, amount. should be a positive integer (1234 for 12.34 euro)
    "currency": "string",  // string, format: currency, optional, minLength: 3, maxLength: 3, currency in ISO 4217 uppercase format. (EUR for euro, ...)
    "effectDate": "string",  // string, format: date-time, optional, minLength: 25, maxLength: 25, When the subscription starts
    "initialAmount": 0,  // integer, optional, min: 0, minLength: 1, maxLength: 12, Amount of the first installments (in the smallest currency unit) if different from amount attribute
    "initialAmountNumber": 0,  // integer, optional, min: 0, minLength: 1, maxLength: 3, Installment number applied to initialAmount
    "_type": "string"  // string, required, maxLength: 255, object type name
  }
}
```
