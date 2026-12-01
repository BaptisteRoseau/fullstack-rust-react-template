# notifications_webhooks.verify_webhook_signature

A verify webhook signature request.

```jsonc
{
  "auth_algo": "string",  // string, required, maxLength: 100, pattern: "^[a-zA-Z0-9]+$", The algorithm that PayPal uses to generate the signature and that you can use to verify the signature. Extract this value from the `PAYPAL-AUTH-ALGO` response header, which is received with the webhook notification.
  "cert_url": "string",  // string, format: uri, required, maxLength: 500, The X.509 public key certificate. Download the certificate from this URL and use it to verify the signature. Extract this value from the `PAYPAL-CERT-URL` response header, which is received with the webhook notification.
  "transmission_id": "string",  // string, required, maxLength: 50, pattern: "^(?!\d+$)\w+\S+", The ID of the HTTP transmission. Contained in the `PAYPAL-TRANSMISSION-ID` header of the notification message.
  "transmission_sig": "string",  // string, required, maxLength: 500, pattern: "^(?!\d+$)\w+\S+", The PayPal-generated asymmetric signature. Appears in the `PAYPAL-TRANSMISSION-SIG` header of the notification message.
  "transmission_time": "string",  // string, format: date-time, required, maxLength: 100, The date and time of the HTTP transmission, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Appears in the `PAYPAL-TRANSMISSION-TIME` header of the notification message.
  "webhook_id": "string",  // string, required, maxLength: 50, pattern: "^[a-zA-Z0-9]+$", The ID of the webhook as configured in your Developer Portal account.
  "webhook_event": {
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
}
```
