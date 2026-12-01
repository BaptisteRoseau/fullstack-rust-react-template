# network_token_request

The Third Party Network token used to fund a payment.

```jsonc
{
  "number": "string",  // string, required, minLength: 13, maxLength: 19, pattern: "^[0-9]{13,19}$", Third party network token number.
  "expiry": "string",  // string, required
  "cryptogram": "string",  // string, optional, minLength: 28, maxLength: 32, pattern: "^.*$", An Encrypted one-time use value that's sent along with Network Token. This field is not required to be present for recurring transactions.
  "eci_flag": "MASTERCARD_NON_3D_SECURE_TRANSACTION",  // string, optional, enum: "MASTERCARD_NON_3D_SECURE_TRANSACTION", "MASTERCARD_ATTEMPTED_AUTHENTICATION_TRANSACTION", "MASTERCARD_FULLY_AUTHENTICATED_TRANSACTION", "FULLY_AUTHENTICATED_TRANSACTION", "ATTEMPTED_AUTHENTICATION_TRANSACTION", "NON_3D_SECURE_TRANSACTION", Electronic Commerce Indicator (ECI). The ECI value is part of the 2 data elements that indicate the transaction was processed electronically. This should be passed on the authorization transaction to the Gateway/Processor.
  "token_requestor_id": "string"  // string, optional, minLength: 1, maxLength: 11, pattern: "^[0-9A-Z_]+$", A TRID, or a Token Requestor ID, is an identifier used by merchants to request network tokens from card networks. A TRID is a precursor to obtaining a network token for a credit card primary account number (PAN), and will aid in enabling secure card on file (COF) payments and reducing fraud.
}
```
