# POST /payments/{paymentPspReference}/reversals

## Extensions

| Extension | Value |
| --- | --- |
| `sortIndex` | `5` |
| `methodName` | `refundOrCancelPayment` |

| | |
| --- | --- |
| **Method** | `POST` |
| **URL** | `/payments/{paymentPspReference}/reversals` |
| **Full URL** | `https://checkout-test.adyen.com/v72/payments/{paymentPspReference}/reversals` |
| **Auth** | BasicAuth; ApiKeyAuth |
| **Request Content-Type** | `application/json` |

## Input

### Path Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `paymentPspReference` | string | Yes | The [`pspReference`](https://docs.adyen.com/api-explorer/Checkout/latest/post/payments#responses-200-pspReference) of the payment that you want to reverse. |

### Payload

```jsonc
{
  "applicationInfo": {
    "adyenLibrary": {
      "name": "string",  // string, optional, Name of the field. For example, Name of External Platform.
      "version": "string"  // string, optional, Version of the field. For example, Version of External Platform.
    },
    "adyenPaymentSource": {
      "name": "string",  // string, optional, Name of the field. For example, Name of External Platform.
      "version": "string"  // string, optional, Version of the field. For example, Version of External Platform.
    },
    "externalPlatform": {
      "integrator": "string",  // string, optional, External platform integrator.
      "name": "string",  // string, optional, Name of the field. For example, Name of External Platform.
      "version": "string"  // string, optional, Version of the field. For example, Version of External Platform.
    },
    "merchantApplication": {
      "name": "string",  // string, optional, Name of the field. For example, Name of External Platform.
      "version": "string"  // string, optional, Version of the field. For example, Version of External Platform.
    },
    "merchantDevice": {
      "os": "string",  // string, optional, Operating system running on the merchant device.
      "osVersion": "string",  // string, optional, Version of the operating system on the merchant device.
      "reference": "string"  // string, optional, Merchant device reference.
    },
    "shopperInteractionDevice": {
      "locale": "string",  // string, optional, Locale on the shopper interaction device.
      "os": "string",  // string, optional, Operating system running on the shopper interaction device.
      "osVersion": "string"  // string, optional, Version of the operating system on the shopper interaction device.
    }
  },
  "merchantAccount": "string",  // string, required, The merchant account that is used to process the payment.
  "reference": "string"  // string, optional, Your reference for the reversal request. Maximum length: 80 characters.
}
```

## Response 201

**Response Content-Type:** `application/json`

Created - the request has been fulfilled and has resulted in one or more new
resources being created.

### Response Headers (201)

| Header | Type | Description |
| --- | --- | --- |
| `Idempotency-Key` | string | The idempotency key used for processing the request. Present if the key was provided in the request. |

```jsonc
{
  "merchantAccount": "string",  // string, required, The merchant account that is used to process the payment.
  "paymentPspReference": "string",  // string, required, The [`pspReference`](https://docs.adyen.com/api-explorer/Checkout/latest/post/payments#responses-200-pspReference) of the payment to reverse.
  "pspReference": "string",  // string, required, Adyen's 16-character reference associated with the reversal request.
  "reference": "string",  // string, optional, Your reference for the reversal request.
  "status": "received"  // string, required, enum: "received", The status of your request. This will always have the value **received**.
}
```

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

### Response Headers (422)

| Header | Type | Description |
| --- | --- | --- |
| `Idempotency-Key` | string | The idempotency key used for processing the request. Present if the key was provided in the request. |

See [ServiceError](../../schemas/service-error.md)

## Response 500

**Response Content-Type:** `application/json`

Internal Server Error - the server could not process the request.

See [ServiceError](../../schemas/service-error.md)
