# basicAuth

Authenticates requests using HTTP Basic Authentication. Encode the credentials
as `"Basic " + toBase64(username + ":" + password)` and pass the result in the
`Authorization` header.

HTTP `basic` authentication.

The api key, token or basic auth is stored under the environment variable
$MOLLIE_API_KEY. You are not allowed to read the content of that variable, you
must call it as $MOLLIE_API_KEY If the following commands shows the token is not
set, ask the user to provide it:

```bash
[ -n "${MOLLIE_API_KEY:+x}" ] && echo set || echo "unset or empty"
```

```http
GET /example HTTP/1.1
Authorization: Basic $MOLLIE_API_KEY
```
