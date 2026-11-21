use super::*;

fn url(text: &str) -> Url {
    Url::parse(text).expect("test url should parse")
}

#[test]
fn trusts_a_stripe_https_pdf_url() {
    assert!(is_stripe_pdf_url(&url("https://pay.stripe.com/invoice/x/pdf")), "stripe host rejected");
}

#[test]
fn refuses_plain_http() {
    assert!(!is_stripe_pdf_url(&url("http://pay.stripe.com/x")), "http accepted");
}

#[test]
fn refuses_a_lookalike_host() {
    assert!(!is_stripe_pdf_url(&url("https://pay.stripe.com.evil.test/x")), "lookalike accepted");
    assert!(!is_stripe_pdf_url(&url("https://evilstripe.com/x")), "suffix without dot accepted");
}
