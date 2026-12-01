# POST /V4/Subscription/Get

| | |
| --- | --- |
| **Method** | `POST` |
| **URL** | `/V4/Subscription/Get` |
| **Full URL** | `https://api.systempay.fr/api-payment/V4/Subscription/Get` |
| **Auth** | basicAuth |
| **Request Content-Type** | `application/json` |

## Input

### Payload

```jsonc
{
  "subscriptionId": "string",  // string, required, maxLength: 64, subscription reference defined by the merchant
  "paymentMethodToken": "string"  // string, required, minLength: 1, maxLength: 50, previously captured payment method token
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
    "shopId": "string",  // string, required, minLength: 8, maxLength: 8, transaction shop id
    "paymentMethodToken": "string",  // string, required, minLength: 1, maxLength: 50, previously captured payment method token
    "orderId": "string",  // string, required, maxLength: 64, order reference defined by the merchant
    "metadata": null,  // object, required, maxLength: 16000, key/value custom metadata defined by the merchant
    "effectDate": "string",  // string, format: date-time, required, minLength: 25, maxLength: 25, When the subscription starts
    "cancelDate": "string",  // string, format: date-time, required, minLength: 25, maxLength: 25, Cancellation date of an installment payment
    "initialAmount": 0,  // integer, optional, min: 0, minLength: 1, maxLength: 12, Amount of the first installments (in the smallest currency unit) if different from amount attribute
    "initialAmountNumber": 0,  // integer, required, min: 0, minLength: 1, maxLength: 3, Installment number applied to initialAmount
    "amount": 0,  // integer, optional, min: 0, minLength: 1, maxLength: 12, amount. should be a positive integer (1234 for 12.34 euro)
    "currency": "string",  // string, format: currency, optional, minLength: 3, maxLength: 3, currency in ISO 4217 uppercase format. (EUR for euro, ...)
    "pastPaymentsNumber": 0,  // integer, required, min: 0, minLength: 1, maxLength: 6, Number of previous installments
    "totalPaymentsNumber": 0,  // integer, required, min: 0, minLength: 1, maxLength: 6, Total number of installments.
    "rrule": "string",  // string, required, maxLength: 255, Description of the subscription rule.
    "description": "string",  // string, required, maxLength: 255, comment visible in the transaction history in the Back Office
    "_type": "string"  // string, required, maxLength: 255, object type name
  }
}
```
