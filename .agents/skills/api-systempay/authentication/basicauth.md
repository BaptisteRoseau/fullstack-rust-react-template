# basicAuth

Username is the shop id, password is the test or production password.

HTTP `basic` authentication.

The api key, token or basic auth is stored under the environment variable
$SYSTEMPAY_CREDENTIALS. You are not allowed to read the content of that
variable, you must call it as $SYSTEMPAY_CREDENTIALS If the following commands
shows the token is not set, ask the user to provide it:

```bash
[ -n "${SYSTEMPAY_CREDENTIALS:+x}" ] && echo set || echo "unset or empty"
```

```http
GET /example HTTP/1.1
Authorization: Basic $SYSTEMPAY_CREDENTIALS
```
