//! Google Tag Manager snippets for Laravel for Rust, configured from the database.
//!
//! [`GtmSettings`] is stored with
//! [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings) in the
//! same `gtm` group as the PHP package. [`render`] returns the HTML for your layout.

#[allow(unused_imports)]
use laravel_rust_settings::Settings;
use serde::{Deserialize, Serialize};

/// HTML-escape text for content and quoted attributes.
#[allow(dead_code)]
fn e(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

/// A JSON value safe inside a `<script>` (Laravel's `Js::from` / `@json` with the HEX flags).
#[allow(dead_code)]
fn js(value: impl Serialize) -> String {
    serde_json::to_string(&value)
        .unwrap_or_default()
        .replace('<', "\\u003C")
        .replace('>', "\\u003E")
        .replace('&', "\\u0026")
        .replace('\'', "\\u0027")
}

#[allow(dead_code)]
fn nonce_attribute(nonce: Option<&str>) -> String {
    nonce.map_or_else(String::new, |nonce| format!(" nonce=\"{}\"", e(nonce)))
}

/// The `gtm` settings group.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GtmSettings {
    /// Container ID, `GTM-XXXXXXX`. Anything else = no snippet.
    pub gtm_id: String,
}

impl Settings for GtmSettings {
    const GROUP: &'static str = "gtm";
}

impl GtmSettings {
    /// `GTM-` followed by uppercase letters and digits.
    #[must_use]
    pub fn has_valid_id(&self) -> bool {
        self.gtm_id.strip_prefix("GTM-").is_some_and(|rest| {
            !rest.is_empty()
                && rest
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        })
    }
}

/// The `<head>` snippet, or `""` without a valid container ID.
#[must_use]
pub fn script(settings: &GtmSettings, nonce: Option<&str>) -> String {
    if !settings.has_valid_id() {
        return String::new();
    }
    format!(
        r"<!-- Google Tag Manager -->
<script{}>(function(w,d,s,l,i){{w[l]=w[l]||[];w[l].push({{'gtm.start':
new Date().getTime(),event:'gtm.js'}});var f=d.getElementsByTagName(s)[0],
j=d.createElement(s),dl=l!='dataLayer'?'&l='+l:'';j.async=true;j.src=
'https://www.googletagmanager.com/gtm.js?id='+i+dl;var n=d.querySelector('[nonce]');
n&&j.setAttribute('nonce',n.nonce||n.getAttribute('nonce'));f.parentNode.insertBefore(j,f);
}})(window,document,'script','dataLayer',{});</script>
<!-- End Google Tag Manager -->",
        nonce_attribute(nonce),
        js(&settings.gtm_id)
    )
}

/// The `<noscript>` iframe for right after `<body>`, or `""` without a valid container ID.
/// Leave it out when a cookie banner holds GTM until consent.
#[must_use]
pub fn noscript(settings: &GtmSettings) -> String {
    if !settings.has_valid_id() {
        return String::new();
    }
    format!(
        r#"<!-- Google Tag Manager (noscript) -->
<noscript><iframe src="https://www.googletagmanager.com/ns.html?id={}" height="0" width="0" style="display:none;visibility:hidden"></iframe></noscript>
<!-- End Google Tag Manager (noscript) -->"#,
        settings.gtm_id
    )
}

/// [`noscript`] with the stored settings.
///
/// # Errors
///
/// When the settings can't be read.
pub async fn render_body() -> laravel::Result<String> {
    Ok(noscript(
        &laravel_rust_settings::get::<GtmSettings>().await?,
    ))
}

/// [`script`] with the stored settings and the request's CSP nonce
/// (`laravel::view::csp_nonce`, set by e.g. laravel-rust-security-headers).
///
/// # Errors
///
/// When the settings can't be read.
pub async fn render() -> laravel::Result<String> {
    let settings = laravel_rust_settings::get::<GtmSettings>().await?;
    Ok(script(&settings, laravel::view::csp_nonce().as_deref()))
}
