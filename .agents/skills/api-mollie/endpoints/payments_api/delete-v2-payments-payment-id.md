# DELETE /v2/payments/{paymentId}

## Extensions

| Extension | Value |
| --- | --- |
| `speakeasy-name-override` | `cancel` |
| `speakeasy-group` | `payments` |

| | |
| --- | --- |
| **Method** | `DELETE` |
| **URL** | `/v2/payments/{paymentId}` |
| **Full URL** | `https://api.mollie.com/v2/payments/{paymentId}` |
| **Auth** | apiKey; advancedAccessToken (scopes: payments.write); oAuth (scopes: payments.write) |

## Input

### Payload

```jsonc
{
  "testmode": false  // array[boolean, null], optional, Whether to create the entity in test mode or live mode.  Most API credentials are specifically created for either live mode or test mode, in which case this parameter must not be sent. For organization-level credentials such as OAuth access tokens, you can enable test mode by setting `testmode` to `true`.
}
```

## Response 200

**Response Content-Type:** `application/hal+json`

The canceled payment object.

See [payment-response](../../schemas/payment-response.md)

## Response 404

**Response Content-Type:** `application/hal+json`

No entity with this ID exists.

See [error-response](../../schemas/error-response.md)

## Response 422

**Response Content-Type:** `application/hal+json`

The request contains issues. For example, if you are trying to cancel a payment
that can no longer be canceled.

See [error-response](../../schemas/error-response.md)

## Response 429

**Response Content-Type:** `application/hal+json`

Rate Limit has been reached.

See [error-response](../../schemas/error-response.md)
