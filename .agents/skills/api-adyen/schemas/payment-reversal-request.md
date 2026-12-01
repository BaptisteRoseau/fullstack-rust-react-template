# PaymentReversalRequest

```jsonc
{
  "applicationInfo": {
    "adyenLibrary": {
      "name": "string",  // string, optional, Name of the field. For example, Name of External Platform.
      "version": "string"  // string, optional, Version of the field. For example, Version of External Platform.
    },
    "adyenPaymentSource": {
      "name": "string",  // string, optional, Name of the field. For example, Name of External Platform.
      "version": "string"  // string, optional, Version of the field. For example, Version of External Platform.
    },
    "externalPlatform": {
      "integrator": "string",  // string, optional, External platform integrator.
      "name": "string",  // string, optional, Name of the field. For example, Name of External Platform.
      "version": "string"  // string, optional, Version of the field. For example, Version of External Platform.
    },
    "merchantApplication": {
      "name": "string",  // string, optional, Name of the field. For example, Name of External Platform.
      "version": "string"  // string, optional, Version of the field. For example, Version of External Platform.
    },
    "merchantDevice": {
      "os": "string",  // string, optional, Operating system running on the merchant device.
      "osVersion": "string",  // string, optional, Version of the operating system on the merchant device.
      "reference": "string"  // string, optional, Merchant device reference.
    },
    "shopperInteractionDevice": {
      "locale": "string",  // string, optional, Locale on the shopper interaction device.
      "os": "string",  // string, optional, Operating system running on the shopper interaction device.
      "osVersion": "string"  // string, optional, Version of the operating system on the shopper interaction device.
    }
  },
  "merchantAccount": "string",  // string, required, The merchant account that is used to process the payment.
  "reference": "string"  // string, optional, Your reference for the reversal request. Maximum length: 80 characters.
}
```
