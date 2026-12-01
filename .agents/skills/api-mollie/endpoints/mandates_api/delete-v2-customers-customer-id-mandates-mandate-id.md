# DELETE /v2/customers/{customerId}/mandates/{mandateId}

## Extensions

| Extension | Value |
| --- | --- |
| `speakeasy-name-override` | `revoke` |
| `speakeasy-group` | `mandates` |

| | |
| --- | --- |
| **Method** | `DELETE` |
| **URL** | `/v2/customers/{customerId}/mandates/{mandateId}` |
| **Full URL** | `https://api.mollie.com/v2/customers/{customerId}/mandates/{mandateId}` |
| **Auth** | apiKey; advancedAccessToken (scopes: mandates.write); oAuth (scopes: mandates.write) |

## Input

### Payload

```jsonc
{
  "testmode": false  // array[boolean, null], optional, Most API credentials are specifically created for either live mode or test mode, in which case this parameter must not be sent. For organization-level credentials such as OAuth access tokens, you can enable test mode by setting `testmode` to `true`.  Test entities cannot be retrieved when the endpoint is set to live mode, and vice versa.
}
```

## Response 204

An empty response.

## Response 404

**Response Content-Type:** `application/hal+json`

No entity with this ID exists.

See [error-response](../../schemas/error-response.md)

## Response 429

**Response Content-Type:** `application/hal+json`

Rate Limit has been reached.

See [error-response](../../schemas/error-response.md)
