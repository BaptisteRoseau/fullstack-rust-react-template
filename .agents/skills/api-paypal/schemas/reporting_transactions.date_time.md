# reporting_transactions.date_time

The date and time, in [Internet date and time
format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required
while fractional seconds are optional.**Note:** The regular expression provides
guidance but does not reject all invalid dates.

```jsonc
"string"  // string, format: ppaas_date_time_v3, minLength: 20, maxLength: 64, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])[T,t]([0-1][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)([.][0-9]+)?([Zz]|[+-][0-9]{2}:[0-9]{2})$", The date and time, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required while fractional seconds are optional.<blockquote><strong>Note:</strong> The regular expression provides guidance but does not reject all invalid dates.</blockquote>
```
