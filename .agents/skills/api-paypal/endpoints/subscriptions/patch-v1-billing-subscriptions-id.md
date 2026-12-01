# PATCH /v1/billing/subscriptions/{id}

| | |
| --- | --- |
| **Method** | `PATCH` |
| **URL** | `/v1/billing/subscriptions/{id}` |
| **Full URL** | `https://api-m.paypal.com/v1/billing/subscriptions/{id}` |
| **Auth** | Oauth2 (scopes: <https://uri.paypal.com/services/subscriptions>) |
| **Request Content-Type** | `application/json` |

## Input

### Path Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `id` | string | Yes | The ID of the subscription. |

### Payload

```jsonc
[
  {
    "op": "add",  // string, required, enum: "add", "remove", "replace", "move", "copy", "test", The operation.
    "path": "string",  // string, optional, The <a href="https://tools.ietf.org/html/rfc6901">JSON Pointer</a> to the target document location at which to complete the operation.
    "value": null,  // any, optional, The value to apply. The <code>remove</code>, <code>copy</code>, and <code>move</code> operations do not require a value. Since <a href="https://www.rfc-editor.org/rfc/rfc69021">JSON Patch</a> allows any type for <code>value</code>, the <code>type</code> property is not specified.
    "from": "string"  // string, optional, The <a href="https://tools.ietf.org/html/rfc6901">JSON Pointer</a> to the target document location from which to move the value. Required for the <code>move</code> operation.
  }
]
```

## Response 204

A successful request returns the HTTP `204 No Content` status code with no JSON
response body.

## Response 400

**Response Content-Type:** `application/json`

Request is not well-formed, syntactically incorrect, or violates schema.

```jsonc
{
  "name": "INVALID_REQUEST",  // string, optional, enum: "INVALID_REQUEST"
  "message": "Request is not well-formed, syntactically incorrect, or violates schema.",  // string, optional, enum: "Request is not well-formed, syntactically incorrect, or violates schema."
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

## Response 422

**Response Content-Type:** `application/json`

The requested action could not be performed, semantically incorrect, or failed
business validation.

```jsonc
{
  "name": "UNPROCESSABLE_ENTITY",  // string, optional, enum: "UNPROCESSABLE_ENTITY"
  "message": "The requested action could not be performed, semantically incorrect, or failed business validation.",  // string, optional, enum: "The requested action could not be performed, semantically incorrect, or failed business validation."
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
