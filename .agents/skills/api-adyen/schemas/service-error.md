# ServiceError

```jsonc
{
  "additionalData": null,  // object, optional, Contains additional information about the payment. Some data fields are included only if you select them first. Go to **Customer Area** > **Developers** > **Additional data**.
  "errorCode": "string",  // string, optional, The error code mapped to the error message.
  "errorType": "string",  // string, optional, The category of the error.
  "message": "string",  // string, optional, A short explanation of the issue.
  "pspReference": "string",  // string, optional, The PSP reference of the payment.
  "status": 0  // integer (int32), optional, The HTTP response status.
}
```
