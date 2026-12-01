# BasicAuth

HTTP `basic` authentication.

The api key, token or basic auth is stored under the environment variable
$ADYEN_API_KEY. You are not allowed to read the content of that variable, you
must call it as $ADYEN_API_KEY If the following commands shows the token is not
set, ask the user to provide it:

```bash
[ -n "${ADYEN_API_KEY:+x}" ] && echo set || echo "unset or empty"
```

```http
GET /example HTTP/1.1
Authorization: Basic $ADYEN_API_KEY
```
