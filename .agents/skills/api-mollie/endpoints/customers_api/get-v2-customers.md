# GET /v2/customers

## Extensions

| Extension | Value |
| --- | --- |
| `speakeasy-name-override` | `list` |
| `speakeasy-group` | `customers` |

| | |
| --- | --- |
| **Method** | `GET` |
| **URL** | `/v2/customers` |
| **Full URL** | `https://api.mollie.com/v2/customers` |
| **Auth** | apiKey; advancedAccessToken (scopes: customers.read); oAuth (scopes: customers.read) |

## Input

### Query Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `from` | string | No | Provide an ID to start the result set from the item with the given ID and onwards. This allows you to paginate the result set. |
| `limit` | array[integer, null] (1..250) | No | The maximum number of items to return. Defaults to 50 items. |
| `sort` | string (`asc`, `desc`) | No | Used for setting the direction of the result set. Defaults to descending order, meaning the results are ordered from newest to oldest. |
| `testmode` | boolean | No | Most API credentials are specifically created for either live mode or test mode. In those cases the `testmode` query parameter must not be sent. For organization-level credentials such as OAuth access tokens, you can enable test mode by setting the `testmode` query parameter to `true`.  Test entities cannot be retrieved when the endpoint is set to live mode, and vice versa. |

## Response 200

**Response Content-Type:** `application/hal+json`

A list of customer objects.

```jsonc
{
  "count": 5,  // integer, required, min: 0, max: 250, The number of items in this result set. If more items are available, a `_links.next` URL will be present in the result as well.  The maximum number of items per result set is controlled by the `limit` property provided in the request. The default limit is 50 items.
  "_embedded": {
    "customers": [  // array of list-customer-response, required
      {
        "resource": "customer",  // string, required, Indicates the response contains a customer object. Will always contain the string `customer` for this endpoint.
        "id": "string",  // string, required, The identifier uniquely referring to this customer. Example: `cst_vsKJpSsabw`.
        "mode": "live",  // string, required, enum: "live", "test", Whether this entity was created in live mode or in test mode.
        "name": "John Doe",  // array[string, null], required, The full name of the customer.
        "email": "example@email.com",  // array[string, null], required, The email address of the customer.  If the domain contains non-ASCII characters, encode it as Punycode per [RFC 3492](https://www.rfc-editor.org/rfc/rfc3492).
        "locale": "en_US",  // array[string, null], required, enum: "ca_ES", "cs_CZ", "da_DK", "de_AT", "de_CH", "de_DE", "de_LU", "el_GR", "en_BE", "en_GB", "en_NL", "en_US", "es_ES", "fi_FI", "fr_BE", "fr_FR", "fr_LU", "hu_HU", "is_IS", "it_IT", "lt_LT", "lv_LV", "nb_NO", "nl_BE", "nl_NL", "pl_PL", "pt_PT", "sk_SK", "sl_SI", "sv_SE", "tr_TR", null, Sets the language for customer-facing content and communications.
        "metadata": null,  // any, required, Provide any data you like, for example a string or a JSON object. We will save the data alongside the entity. Whenever you fetch the entity with our API, we will also include the metadata. You can use up to approximately 1kB.
        "createdAt": "2024-03-20T09:13:37+00:00",  // string, required, The entity's date and time of creation, in [ISO 8601](https://en.wikipedia.org/wiki/ISO_8601) format.
        "testmode": false,  // array[boolean, null], optional, Whether to create the entity in test mode or live mode.  Most API credentials are specifically created for either live mode or test mode, in which case this parameter must not be sent. For organization-level credentials such as OAuth access tokens, you can enable test mode by setting `testmode` to `true`.
        "_links": {
          "self": {
            "href": "https://...",  // string, required, The actual URL string.
            "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
          },
          "dashboard": {
            "href": "https://...",  // string, required, The actual URL string.
            "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
          },
          "payments": {
            "href": "https://...",  // string, optional, The actual URL string.
            "type": "application/hal+json"  // string, optional, The content type of the page or endpoint the URL points to.
          },
          "mandates": {
            "href": "https://...",  // string, optional, The actual URL string.
            "type": "application/hal+json"  // string, optional, The content type of the page or endpoint the URL points to.
          },
          "subscriptions": {
            "href": "https://...",  // string, optional, The actual URL string.
            "type": "application/hal+json"  // string, optional, The content type of the page or endpoint the URL points to.
          }
        }
      }
    ]
  },
  "_links": {
    "self": {
      "href": "https://...",  // string, required, The actual URL string.
      "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
    },
    "previous": {
      "href": "https://...",  // string, optional, The actual URL string.
      "type": "application/hal+json"  // string, optional, The content type of the page or endpoint the URL points to.
    },
    "next": {
      "href": "https://...",  // string, optional, The actual URL string.
      "type": "application/hal+json"  // string, optional, The content type of the page or endpoint the URL points to.
    },
    "documentation": {
      "href": "https://...",  // string, required, The actual URL string.
      "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
    }
  }
}
```

## Response 400

**Response Content-Type:** `application/hal+json`

The request contains issues. For example, if the specified `from` value is not a
valid ID.

See [error-response](../../schemas/error-response.md)

## Response 404

**Response Content-Type:** `application/hal+json`

No entity with this ID exists.

See [error-response](../../schemas/error-response.md)

## Response 429

**Response Content-Type:** `application/hal+json`

Rate Limit has been reached.

See [error-response](../../schemas/error-response.md)
