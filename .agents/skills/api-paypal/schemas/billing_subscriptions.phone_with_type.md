# billing_subscriptions.phone_with_type

The phone information.

```jsonc
{
  "phone_type": "FAX",  // string, optional, enum: "FAX", "HOME", "MOBILE", "OTHER", "PAGER", The phone type.
  "phone_number": {
    "national_number": "string"  // string, required, minLength: 1, maxLength: 14, pattern: "^[0-9]{1,14}?$", The national number, in its canonical international [E.164 numbering plan format](https://www.itu.int/rec/T-REC-E.164/en). The combined length of the country calling code (CC) and the national number must not be greater than 15 digits. The national number consists of a national destination code (NDC) and subscriber number (SN).
  }
}
```
