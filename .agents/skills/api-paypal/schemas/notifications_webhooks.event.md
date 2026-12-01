# notifications_webhooks.event

A webhook event notification.

```jsonc
{
  "id": "string",  // string, optional, The ID of the webhook event notification.
  "create_time": "string",  // string, format: date-time, optional, The date and time when the webhook event notification was created, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6).
  "resource_type": "string",  // string, optional, The name of the resource related to the webhook notification event.
  "event_version": "string",  // string, optional, pattern: "^([0-9]+.[0-9]+)$", The event version in the webhook notification.
  "event_type": "string",  // string, optional, The event that triggered the webhook event notification.
  "summary": "string",  // string, optional, A summary description for the event notification.
  "resource_version": "string",  // string, optional, pattern: "^([0-9]+.[0-9]+)$", The resource version in the webhook notification.
  "resource": null,  // object, optional, The resource that triggered the webhook event notification.
  "links": [  // array of notifications_webhooks.link_description, optional
    {
      "href": "string",  // string, required, The complete target URL. To make the related call, combine the method with this [URI Template-formatted](https://tools.ietf.org/html/rfc6570) link. For pre-processing, include the `$`, `(`, and `)` characters. The `href` is the key HATEOAS component that links a completed call with a subsequent call.
      "rel": "string",  // string, required, The [link relation type](https://tools.ietf.org/html/rfc5988#section-4), which serves as an ID for a link that unambiguously describes the semantics of the link. See [Link Relations](https://www.iana.org/assignments/link-relations/link-relations.xhtml).
      "method": "GET"  // string, optional, enum: "GET", "POST", "PUT", "DELETE", "HEAD", "CONNECT", "OPTIONS", "PATCH", The HTTP method required to make the related call.
    }
  ]
}
```
