# GET /v1/billing/subscriptions/{id}

| | |
| --- | --- |
| **Method** | `GET` |
| **URL** | `/v1/billing/subscriptions/{id}` |
| **Full URL** | `https://api-m.paypal.com/v1/billing/subscriptions/{id}` |
| **Auth** | Oauth2 (scopes: <https://uri.paypal.com/services/subscriptions>) |

## Input

### Path Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `id` | string | Yes | The ID of the subscription. |

### Query Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `fields` | string (max_len:100) | No | List of fields that are to be returned in the response. Possible value for fields are last_failed_payment and plan. |

## Response 200

**Response Content-Type:** `application/json`

A successful request returns the HTTP `200 OK` status code and a JSON response
body that shows subscription details.

See
[billing_subscriptions.subscription](../../schemas/billing_subscriptions.subscription.md)

## Response 401

**Response Content-Type:** `application/json`

Authentication failed due to missing authorization header, or invalid
authentication credentials.

```jsonc
{
  "name": "AUTHENTICATION_FAILURE",  // string, optional, enum: "AUTHENTICATION_FAILURE"
  "message": "Authentication failed due to missing authorization header, or invalid authentication credentials.",  // string, optional, enum: "Authentication failed due to missing authorization header, or invalid authentication credentials."
  "details": [  // array of billing_subscriptions.error_details, optional
    {
      "field": "string",  // string, optional, The field that caused the error. If this field is in the body, set this value to the field's JSON pointer value. Required for client-side errors.
      "value": "string",  // string, optional, The value of the field that caused the error.
      "location": "body",  // string, optional, enum: "body", "path", "query", The location of the field that caused the error. Value is `body`, `path`, or `query`.
      "issue": "string",  // string, required, The unique, fine-grained application-level error code.
      "description": "string"  // string, optional, The human-readable description for an issue. The description can change over the lifetime of an API, so clients must not depend on this value.
    }
  ],
  "debug_id": "string",  // string, optional, The PayPal internal ID. Used for correlation purposes.
  "links": [  // array of billing_subscriptions.error_link_description, optional
    {
      "href": "string",  // string, required, minLength: 0, maxLength: 20000, pattern: "^.*$", The complete target URL. To make the related call, combine the method with this [URI Template-formatted](https://tools.ietf.org/html/rfc6570) link. For pre-processing, include the `$`, `(`, and `)` characters. The `href` is the key HATEOAS component that links a completed call with a subsequent call.
      "rel": "string",  // string, required, minLength: 0, maxLength: 100, pattern: "^.*$", The [link relation type](https://tools.ietf.org/html/rfc5988#section-4), which serves as an ID for a link that unambiguously describes the semantics of the link. See [Link Relations](https://www.iana.org/assignments/link-relations/link-relations.xhtml).
      "method": "GET"  // string, optional, minLength: 3, maxLength: 6, pattern: "^[A-Z]*$", enum: "GET", "POST", "PUT", "DELETE", "PATCH", The HTTP method required to make the related call.
    }
  ]
}
```

## Response 403

**Response Content-Type:** `application/json`

Authorization failed due to insufficient permissions.

```jsonc
{
  "name": "NOT_AUTHORIZED",  // string, optional, enum: "NOT_AUTHORIZED"
  "message": "Authorization failed due to insufficient permissions.",  // string, optional, enum: "Authorization failed due to insufficient permissions."
  "details": [  // array of billing_subscriptions.error_details, optional
    {
      "field": "string",  // string, optional, The field that caused the error. If this field is in the body, set this value to the field's JSON pointer value. Required for client-side errors.
      "value": "string",  // string, optional, The value of the field that caused the error.
      "location": "body",  // string, optional, enum: "body", "path", "query", The location of the field that caused the error. Value is `body`, `path`, or `query`.
      "issue": "string",  // string, required, The unique, fine-grained application-level error code.
      "description": "string"  // string, optional, The human-readable description for an issue. The description can change over the lifetime of an API, so clients must not depend on this value.
    }
  ],
  "debug_id": "string",  // string, optional, The PayPal internal ID. Used for correlation purposes.
  "links": [  // array of billing_subscriptions.error_link_description, optional
    {
      "href": "string",  // string, required, minLength: 0, maxLength: 20000, pattern: "^.*$", The complete target URL. To make the related call, combine the method with this [URI Template-formatted](https://tools.ietf.org/html/rfc6570) link. For pre-processing, include the `$`, `(`, and `)` characters. The `href` is the key HATEOAS component that links a completed call with a subsequent call.
      "rel": "string",  // string, required, minLength: 0, maxLength: 100, pattern: "^.*$", The [link relation type](https://tools.ietf.org/html/rfc5988#section-4), which serves as an ID for a link that unambiguously describes the semantics of the link. See [Link Relations](https://www.iana.org/assignments/link-relations/link-relations.xhtml).
      "method": "GET"  // string, optional, minLength: 3, maxLength: 6, pattern: "^[A-Z]*$", enum: "GET", "POST", "PUT", "DELETE", "PATCH", The HTTP method required to make the related call.
    }
  ]
}
```

## Response 404

**Response Content-Type:** `application/json`

The specified resource does not exist.

```jsonc
{
  "name": "RESOURCE_NOT_FOUND",  // string, optional, enum: "RESOURCE_NOT_FOUND"
  "message": "The specified resource does not exist.",  // string, optional, enum: "The specified resource does not exist."
  "details": [  // array of billing_subscriptions.error_details, optional
    {
      "field": "string",  // string, optional, The field that caused the error. If this field is in the body, set this value to the field's JSON pointer value. Required for client-side errors.
      "value": "string",  // string, optional, The value of the field that caused the error.
      "location": "body",  // string, optional, enum: "body", "path", "query", The location of the field that caused the error. Value is `body`, `path`, or `query`.
      "issue": "string",  // string, required, The unique, fine-grained application-level error code.
      "description": "string"  // string, optional, The human-readable description for an issue. The description can change over the lifetime of an API, so clients must not depend on this value.
    }
  ],
  "debug_id": "string",  // string, optional, The PayPal internal ID. Used for correlation purposes.
  "links": [  // array of billing_subscriptions.error_link_description, optional
    {
      "href": "string",  // string, required, minLength: 0, maxLength: 20000, pattern: "^.*$", The complete target URL. To make the related call, combine the method with this [URI Template-formatted](https://tools.ietf.org/html/rfc6570) link. For pre-processing, include the `$`, `(`, and `)` characters. The `href` is the key HATEOAS component that links a completed call with a subsequent call.
      "rel": "string",  // string, required, minLength: 0, maxLength: 100, pattern: "^.*$", The [link relation type](https://tools.ietf.org/html/rfc5988#section-4), which serves as an ID for a link that unambiguously describes the semantics of the link. See [Link Relations](https://www.iana.org/assignments/link-relations/link-relations.xhtml).
      "method": "GET"  // string, optional, minLength: 3, maxLength: 6, pattern: "^[A-Z]*$", enum: "GET", "POST", "PUT", "DELETE", "PATCH", The HTTP method required to make the related call.
    }
  ]
}
```

## Response 500

**Response Content-Type:** `application/json`

An internal server error has occurred.

See
[billing_subscriptions.error_500](../../schemas/billing_subscriptions.error_500.md)

## Response default

**Response Content-Type:** `application/json`

The default response.

See
[billing_subscriptions.error_default](../../schemas/billing_subscriptions.error_default.md)
