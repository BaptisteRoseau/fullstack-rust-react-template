# GET /v2/payments/refunds/{refund_id}

| | |
| --- | --- |
| **Method** | `GET` |
| **URL** | `/v2/payments/refunds/{refund_id}` |
| **Full URL** | `https://api-m.paypal.com/v2/payments/refunds/{refund_id}` |
| **Auth** | Oauth2 (scopes: <https://uri.paypal.com/services/payments/refund>) |

## Input

### Path Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `refund_id` | string (max_len:2147483647) | Yes | The PayPal-generated ID for the refund for which to show details. |

## Response 200

**Response Content-Type:** `application/json`

A successful request returns the HTTP `200 OK` status code and a JSON response
body that shows refund details.

See [payments_payment.refund](../../schemas/payments_payment.refund.md)

## Response 401

**Response Content-Type:** `application/json`

Unauthorized.

See [error](../../schemas/error.md)

## Response 403

**Response Content-Type:** `application/json`

Forbidden.

See [error](../../schemas/error.md)

## Response 404

**Response Content-Type:** `application/json`

Not Found.

See [error](../../schemas/error.md)

## Response 500

**Response Content-Type:** `application/json`

Internal Server Error.

See [error](../../schemas/error.md)

## Response default

**Response Content-Type:** `application/json`

Default response.

See [error](../../schemas/error.md)
