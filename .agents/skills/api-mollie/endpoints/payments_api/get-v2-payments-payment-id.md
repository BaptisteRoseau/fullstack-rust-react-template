# GET /v2/payments/{paymentId}

## Extensions

| Extension | Value |
| --- | --- |
| `speakeasy-name-override` | `get` |
| `speakeasy-group` | `payments` |

| | |
| --- | --- |
| **Method** | `GET` |
| **URL** | `/v2/payments/{paymentId}` |
| **Full URL** | `https://api.mollie.com/v2/payments/{paymentId}` |
| **Auth** | apiKey; advancedAccessToken (scopes: payments.read); oAuth (scopes: payments.read) |

## Input

### Query Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `include` | array[string, null] | No | This endpoint allows you to include additional information via the `include` query string parameter. |
| `embed` | array[string, null] | No | This endpoint allows embedding related API items by appending the following values via the `embed` query string parameter. |
| `testmode` | boolean | No | Most API credentials are specifically created for either live mode or test mode. In those cases the `testmode` query parameter must not be sent. For organization-level credentials such as OAuth access tokens, you can enable test mode by setting the `testmode` query parameter to `true`.  Test entities cannot be retrieved when the endpoint is set to live mode, and vice versa. |

## Response 200

**Response Content-Type:** `application/hal+json`

The payment object.

See [payment-response](../../schemas/payment-response.md)

## Response 404

**Response Content-Type:** `application/hal+json`

No entity with this ID exists.

See [error-response](../../schemas/error-response.md)

## Response 429

**Response Content-Type:** `application/hal+json`

Rate Limit has been reached.

See [error-response](../../schemas/error-response.md)
