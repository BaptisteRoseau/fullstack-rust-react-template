# GET /v2/checkout/orders/{id}

| | |
| --- | --- |
| **Method** | `GET` |
| **URL** | `/v2/checkout/orders/{id}` |
| **Full URL** | `https://api-m.paypal.com/v2/checkout/orders/{id}` |
| **Auth** | Oauth2 (scopes: <https://uri.paypal.com/services/payments/payment>, <https://uri.paypal.com/services/payments/orders/deprecating-jssdk-migration-for-limited-merchants>) |

## Input

### Path Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `id` | string (max_len:36) | Yes | The ID of the order for which to show details. |

### Query Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `fields` | string (max_len:2147483647) | No | A comma-separated list of fields that should be returned for the order. Valid filter field is `payment_source`. |

## Response 200

**Response Content-Type:** `application/json`

A successful request returns the HTTP `200 OK` status code and a JSON response
body that shows order details.

See [order](../../schemas/order.md)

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
