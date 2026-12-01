# POST /V4/Subscription/Cancel

| | |
| --- | --- |
| **Method** | `POST` |
| **URL** | `/V4/Subscription/Cancel` |
| **Full URL** | `https://api.systempay.fr/api-payment/V4/Subscription/Cancel` |
| **Auth** | basicAuth |
| **Request Content-Type** | `application/json` |

## Input

### Payload

```jsonc
{
  "subscriptionId": "string",  // string, required, maxLength: 64, subscription reference defined by the merchant
  "paymentMethodToken": "string",  // string, required, minLength: 1, maxLength: 50, previously captured payment method token
  "terminationDate": "string"  // string, format: date-time, optional, minLength: 25, maxLength: 25, When the subscription terminates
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
    "responseCode": 0,  // integer, required, enum: 0, 0 if previous requested operation succeed
    "_type": "string"  // string, required, maxLength: 255, object type name
  }
}
```
