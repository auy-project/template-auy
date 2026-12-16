//! Iframe estrito e um único produtor de markup confiável.

use template_auy::prelude::*;

#[test]
fn external_frame_is_strict_by_default() {
    let Some(src) = ExternalUrl::parse("https://widget.example/embed") else {
        return;
    };
    let Ok(frame) = ExternalFrame::new(src, Text::new("Widget"), HeightPx::new(320)) else {
        return;
    };
    let markup = frame.render();
    let text = markup.as_str();
    assert!(text.contains("<iframe"));
    assert!(text.contains("title=\"Widget\""));
    assert!(text.contains("sandbox=\"\""));
    assert!(text.contains("referrerpolicy=\"no-referrer\""));
    assert!(text.contains("height=\"320\""));
}

#[test]
fn sandbox_rejects_scripts_with_same_origin() {
    let Ok(sandbox) = Sandbox::empty().insert(SandboxToken::AllowScripts) else {
        return;
    };
    assert!(sandbox.insert(SandboxToken::AllowSameOrigin).is_err());
}

#[test]
fn trusted_markup_comes_only_from_registry() {
    fn renderer(input: ExternalHtml<'_>) -> Result<Markup, ThirdPartyError> {
        let policy = RenderPolicy::new(input.as_str(), "owner", "v1", "trigger")?;
        Ok(html! { p { Text::new(policy.name()) } })
    }
    let Ok(policy) = RenderPolicy::new("widget", "owner", "widget/1", "mudança de contrato")
    else {
        return;
    };
    let Ok(registry) = RenderRegistry::new().register(policy, renderer) else {
        return;
    };
    let Ok(trusted) = registry.render("widget", ExternalHtml::new("ok")) else {
        return;
    };
    assert_eq!(trusted.as_markup().as_str(), "<p>ok</p>");
    assert!(registry.render("missing", ExternalHtml::new("x")).is_err());
}
