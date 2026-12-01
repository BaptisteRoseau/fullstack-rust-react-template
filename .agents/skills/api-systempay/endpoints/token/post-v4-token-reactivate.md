# POST /V4/Token/Reactivate

| | |
| --- | --- |
| **Method** | `POST` |
| **URL** | `/V4/Token/Reactivate` |
| **Full URL** | `https://api.systempay.fr/api-payment/V4/Token/Reactivate` |
| **Auth** | basicAuth |
| **Request Content-Type** | `application/json` |

## Input

### Payload

See [TokenGetRequest](../../schemas/token-get-request.md)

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
