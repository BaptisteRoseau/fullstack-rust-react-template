# POST /v2/payments

## Extensions

| Extension | Value |
| --- | --- |
| `speakeasy-name-override` | `create` |
| `speakeasy-group` | `payments` |

| | |
| --- | --- |
| **Method** | `POST` |
| **URL** | `/v2/payments` |
| **Full URL** | `https://api.mollie.com/v2/payments` |
| **Auth** | apiKey; advancedAccessToken (scopes: payments.write); oAuth (scopes: payments.write) |
| **Request Content-Type** | `application/json` |

## Input

### Query Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `include` | array[string, null] | No | This endpoint allows you to include additional information via the `include` query string parameter. |

### Payload

See [payment-request](../../schemas/payment-request.md)

## Response 201

**Response Content-Type:** `application/hal+json`

The newly created payment object.

See [payment-response](../../schemas/payment-response.md)

## Response 422

**Response Content-Type:** `application/hal+json`

The request contains issues. For example, if a payment description is missing,
or if the specified amount is higher than the maximum allowed amount.

See [error-response](../../schemas/error-response.md)

## Response 429

**Response Content-Type:** `application/hal+json`

Rate Limit has been reached.

See [error-response](../../schemas/error-response.md)

## Response 503

**Response Content-Type:** `application/hal+json`

The payment method supplier is currently unavailable. For example, if you are
setting up an iDEAL payment but the iDEAL network is having issues, we may
return this error response.

See [error-response](../../schemas/error-response.md)
