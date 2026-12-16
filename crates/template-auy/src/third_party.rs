//! Terceiros: iframe estrito por padrão e um único markup confiável registrado.

pub use html_auy::third_party::{
    ExternalFrame, ExternalHtml, RenderPolicy, RenderRegistry, Sandbox, SandboxToken,
    ThirdPartyError, TrustedMarkup,
};
