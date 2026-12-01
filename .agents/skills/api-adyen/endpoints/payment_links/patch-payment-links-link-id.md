# PATCH /paymentLinks/{linkId}

## Extensions

| Extension | Value |
| --- | --- |
| `sortIndex` | `3` |
| `methodName` | `updatePaymentLink` |

| | |
| --- | --- |
| **Method** | `PATCH` |
| **URL** | `/paymentLinks/{linkId}` |
| **Full URL** | `https://checkout-test.adyen.com/v72/paymentLinks/{linkId}` |
| **Auth** | BasicAuth; ApiKeyAuth |
| **Request Content-Type** | `application/json` |

## Input

### Path Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `linkId` | string | Yes | Unique identifier of the payment link. |

### Payload

```jsonc
{
  "status": "expired"  // string, required, enum: "expired", Status of the payment link. Possible values: \* **expired**
}
```

## Response 200

**Response Content-Type:** `application/json`

OK - the request has succeeded.

See [PaymentLinkResponse](../../schemas/payment-link-response.md)

## Response 400

**Response Content-Type:** `application/json`

Bad Request - a problem reading or understanding the request.

See [ServiceError](../../schemas/service-error.md)

## Response 401

**Response Content-Type:** `application/json`

Unauthorized - authentication required.

See [ServiceError](../../schemas/service-error.md)

## Response 403

**Response Content-Type:** `application/json`

Forbidden - insufficient permissions to process the request.

See [ServiceError](../../schemas/service-error.md)

## Response 422

**Response Content-Type:** `application/json`

Unprocessable Entity - a request validation error.

See [ServiceError](../../schemas/service-error.md)

## Response 500

**Response Content-Type:** `application/json`

Internal Server Error - the server could not process the request.

See [ServiceError](../../schemas/service-error.md)
