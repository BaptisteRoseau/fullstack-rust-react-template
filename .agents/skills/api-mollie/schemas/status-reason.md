# status-reason

This object offers details about the status of a payment. Currently it is only
available for point-of-sale payments.

You can find more information about the possible values of this object on [this
page](status-reasons).**

```jsonc
{
  "code": "string",  // string, required
  "message": "The account associated with the card has insufficient funds. The shopper should use another payment method or\ncontact their bank."  // string, required, A description of the status reason, localized according to the payment `locale`.
}
```
