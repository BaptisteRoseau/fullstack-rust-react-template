# assurance_details

Information about cardholder possession validation and cardholder identification
and verifications (ID&V).

```jsonc
{
  "account_verified": false,  // boolean, optional, If true, indicates that Cardholder possession validation has been performed on returned payment credential.
  "card_holder_authenticated": false  // boolean, optional, If true, indicates that identification and verifications (ID&V) was performed on the returned payment credential.If false, the same risk-based authentication can be performed as you would for card transactions. This risk-based authentication can include, but not limited to, step-up with 3D Secure protocol if applicable.
}
```
