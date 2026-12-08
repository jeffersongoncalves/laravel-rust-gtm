use laravel_rust_gtm::{GtmSettings, noscript, script};

fn settings(id: &str) -> GtmSettings {
    GtmSettings { gtm_id: id.into() }
}

#[test]
fn renders_head_and_body_snippets() {
    let head = script(&settings("GTM-AB12"), Some("n"));
    assert!(head.contains(r#"<script nonce="n">"#));
    assert!(head.contains(r#"'script','dataLayer',"GTM-AB12");</script>"#));
    assert!(noscript(&settings("GTM-AB12")).contains("ns.html?id=GTM-AB12\""));
}

#[test]
fn validates_the_container_id() {
    for id in ["", "GTM-", "GTM-ab12", "UA-123", "GTM-AB 12"] {
        assert_eq!(script(&settings(id), None), "", "{id}");
        assert_eq!(noscript(&settings(id)), "", "{id}");
    }
}
