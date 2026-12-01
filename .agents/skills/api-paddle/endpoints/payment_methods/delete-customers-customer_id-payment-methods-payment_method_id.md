# DELETE /customers/{customer_id}/payment-methods/{payment_method_id}

| | |
| --- | --- |
| **Method** | `DELETE` |
| **URL** | `/customers/{customer_id}/payment-methods/{payment_method_id}` |
| **Full URL** | `https://sandbox-api.paddle.com/customers/{customer_id}/payment-methods/{payment_method_id}` |
| **Full URL** | `https://api.paddle.com/customers/{customer_id}/payment-methods/{payment_method_id}` |
| **Auth** | BearerAuth |
| **Docs** | [Delete a payment method for a customer](https://developer.paddle.com/api-reference/payment-methods/delete-payment-method) |

## Input

### Path Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `customer_id` | string | Yes | Paddle ID of the customer entity to work with. |
| `payment_method_id` | string | Yes | Paddle ID of the payment method entity to work with. |

## Response 204

There is no content to send for this request, but the headers may be useful.

### Response Headers (204)

| Header | Type | Description |
| --- | --- | --- |
| `Request-Id` | string | --- |

## Response default

**Response Content-Type:** `application/json`

An unexpected error response.

See [ErrorResponse](../../schemas/error-response.md)
