# stored_payment_source

Provides additional details to process a payment using a `payment_source` that
has been stored or is intended to be stored (also referred to as
stored_credential or card-on-file). Parameter compatibility: -
`payment_type=ONE_TIME` is compatible only with `payment_initiator=CUSTOMER`.-
`usage=FIRST` is compatible only with `payment_initiator=CUSTOMER`.-
`previous_transaction_reference` or `previous_network_transaction_reference` is
compatible only with `payment_initiator=MERCHANT`.- Only one of the parameters -
`previous_transaction_reference` and `previous_network_transaction_reference` -
can be present in the request.

```jsonc
{
  "payment_initiator": "CUSTOMER",  // string, required, enum: "CUSTOMER", "MERCHANT", The person or party who initiated or triggered the payment.
  "payment_type": "ONE_TIME",  // string, required, enum: "ONE_TIME", "RECURRING", "UNSCHEDULED", Indicates the type of the stored payment_source payment.
  "usage": "FIRST",  // string, optional, enum: "FIRST", "SUBSEQUENT", "DERIVED", Indicates if this is a `first` or `subsequent` payment using a stored payment source (also referred to as stored credential or card on file).
  "previous_network_transaction_reference": {
    "id": "string",  // string, required, minLength: 9, maxLength: 36, pattern: "^[a-zA-Z0-9-_@.:&+=*^'~#!$%()]+$", Transaction reference id returned by the scheme. For Visa and Amex, this is the "Tran id" field in response. For MasterCard, this is the "BankNet reference id" field in response. For Discover, this is the "NRID" field in response. The pattern we expect for this field from Visa/Amex/CB/Discover is numeric, Mastercard/BNPP is alphanumeric and Paysecure is alphanumeric with special character -.
    "date": "string",  // string, optional, minLength: 4, maxLength: 4, pattern: "^[0-9]+$", The date that the transaction was authorized by the scheme. This field may not be returned for all networks. MasterCard refers to this field as "BankNet reference date". For some specific networks, such as MasterCard and Discover, this date field is mandatory when the `previous_network_transaction_reference_id` is passed.
    "network": "string",  // string, optional
    "acquirer_reference_number": "string"  // string, optional, minLength: 1, maxLength: 36, pattern: "^[a-zA-Z0-9]+$", Reference ID issued for the card transaction. This ID can be used to track the transaction across processors, card brands and issuing banks.
  }
}
```
