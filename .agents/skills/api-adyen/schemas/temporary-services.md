# TemporaryServices

```jsonc
{
  "employeeName": "string",  // string, optional, The name or ID of the person working in a temporary capacity. \* Format: ASCII \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `enhancedSchemeData.employeeName`
  "endDate": "string",  // string, format: date, optional, The billing period end date. \* Format [ISO 8601](https://www.w3.org/TR/NOTE-datetime): yyyy-MM-dd \* **additionalData key:** `enhancedSchemeData.tempWeekEnding`
  "hourRate": 0,  // integer (int32), optional, The hourly rate for the temporary services, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000 \* **additionalData key:** `enhancedSchemeData.regularHoursRate`
  "hoursWorked": 0,  // integer (int32), optional, The number of hours worked during the billing period. \* Format: Numeric \* **additionalData key:** `enhancedSchemeData.regularHoursWorked`
  "jobDescription": "string",  // string, optional, The job description of the person working in a temporary capacity. \* Format: ASCII \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `enhancedSchemeData.jobDescription`
  "serviceRequestor": "string",  // string, optional, The name of the person requesting the temporary services. \* Format: ASCII \* Must not start with a space or be all spaces. \* Must not be all zeros. \* **additionalData key:** `enhancedSchemeData.requestName`
  "startDate": "string"  // string, format: date, optional, The billing period start date. \* Format [ISO 8601](https://www.w3.org/TR/NOTE-datetime): yyyy-MM-dd \* **additionalData key:** `enhancedSchemeData.tempStartDate`
}
```
