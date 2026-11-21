use super::*;

#[test]
fn never_prints_the_secret() {
    let secret = ClientSecret::new("pi_123_secret_abc");
    let debug = format!("{secret:?}");
    assert!(
        !debug.contains("abc"),
        "the debug output leaked the secret: {debug}"
    );
}

#[test]
fn exposes_the_secret_on_request() {
    let secret = ClientSecret::new("pi_123_secret_abc");
    assert_eq!(secret.expose(), "pi_123_secret_abc", "exposed {:?}", secret.expose());
}

#[test]
fn clones_with_the_same_value() {
    let secret = ClientSecret::new("seti_secret");
    let copy = secret.clone();
    assert_eq!(copy.expose(), secret.expose(), "copy={} original={}", copy.expose(), secret.expose());
}
