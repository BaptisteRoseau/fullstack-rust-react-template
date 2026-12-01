# GET /customers/{customer_id}/payment-methods/{payment_method_id}

| | |
| --- | --- |
| **Method** | `GET` |
| **URL** | `/customers/{customer_id}/payment-methods/{payment_method_id}` |
| **Full URL** | `https://sandbox-api.paddle.com/customers/{customer_id}/payment-methods/{payment_method_id}` |
| **Full URL** | `https://api.paddle.com/customers/{customer_id}/payment-methods/{payment_method_id}` |
| **Auth** | BearerAuth |
| **Docs** | [Get a payment method for a customer](https://developer.paddle.com/api-reference/payment-methods/get-payment-method) |

## Input

### Path Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `customer_id` | string | Yes | Paddle ID of the customer entity to work with. |
| `payment_method_id` | string | Yes | Paddle ID of the payment method entity to work with. |

## Response 200

**Response Content-Type:** `application/json`

The request has succeeded.

### Response Headers (200)

| Header | Type | Description |
| --- | --- | --- |
| `Request-Id` | string | --- |

```jsonc
{
  "data": {
    "id": "string",  // string, required
    "customer_id": "string",  // string, required, Paddle ID of the customer that this payment method is saved for, prefixed with `ctm_`.
    "address_id": "string",  // string, required, Paddle ID of the address for this payment method, prefixed with `add_`.
    "type": "string",  // string, required, Type of payment method saved.
    "card": null,  // any, required, Information about the credit or debit card saved. `null` unless `type` is `card`.
    "paypal": null,  // any, required, Information about the PayPal payment method saved. `null` unless `type` is `paypal`.
    "underlying_details": null,  // any, optional
    "south_korea_local_card": null,  // any, required, Information about the Korean payment method used to pay. `null` unless `type` is `south_korea_local_card`.
    "origin": "string",  // string, required, Describes how this payment method was saved.
    "saved_at": "string",  // string, required
    "updated_at": "string"  // string, required
  },
  "meta": {
    "request_id": "string"  // string, required, Unique ID for the request relating to this response. Provide this when contacting Paddle support about a specific request.
  }
}
```

## Response default

**Response Content-Type:** `application/json`

An unexpected error response.

See [ErrorResponse](../../schemas/error-response.md)
