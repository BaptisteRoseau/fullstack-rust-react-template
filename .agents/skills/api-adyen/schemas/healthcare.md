# Healthcare

```jsonc
{
  "dentalValue": 0,  // integer (int64), optional, The dental amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000
  "otherMedicalValue": 0,  // integer (int64), optional, The other medical amount not covered by the specific categories, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000
  "prescriptionValue": 0,  // integer (int64), optional, The prescription/Rx amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000
  "totalHealthcareValue": 0,  // integer (int64), required, The total healthcare amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000
  "visionPrescriptionValue": 0  // integer (int64), optional, The vision/optical prescription amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes). \* For example, 2000 means USD 20.00. \* Encoding: Numeric \* Max value: 10000000000
}
```
