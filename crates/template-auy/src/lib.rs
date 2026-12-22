//! Contrato público do `template-auy`.
//!
//! O crate descreve views SSR compiladas: a AST é validada antes do deploy e a saída é
//! [`html_auy::Markup`] mais metadados determinísticos para o adaptador HTTP. Não existe
//! `render(template, context)` em produção, I/O, relógio ou leitura de ambiente nesta camada.

#![no_std]

extern crate alloc;

pub use html_auy;
pub use html_auy::JsonForScript;
mod agent;
mod asset;
mod cache;
mod component;
mod form;
mod interaction;
mod metadata;
mod page;
mod parity;
mod partial;
pub mod prelude;
mod rendered;
mod third_party;

pub use agent::{
    AgentFragment, AgentStreamEvent, CancelAgentEffect, ConfirmAgentEffect, ConfirmationDecision,
    ConfirmationId, ConfirmationOutcome, ConfirmationRequest, ConfirmationResult,
    confirmation_form,
};
pub use asset::{
    Asset, AssetKey, AssetKind, AssetManifest, AssetManifestError, AssetMode, AssetOrder,
    AssetPlan, AssetPlanError, AssetPolicy, Assets, CrossOriginMode, MediaMode, OpenPlan,
    ResolvedAsset, ResolvedAssets, SiteAssets, SriMode, StrictPlan,
};
pub use cache::{CacheClass, CachePlan, CspPlan, CspSource, Sha256, VaryKey};
pub use component::Component;
pub use form::{CsrfField, CsrfToken, Form, Method, SubmitKey, UploadMethod};
pub use interaction::{Action, Operation, Path, Permission, ServerFn};
pub use metadata::{AssetMeta, AssetPosition, OperationMeta, View};
pub use page::{TemplatePage, TemplatePageError};
pub use parity::{ParityMode, ParityOutcome, ParityReport, compare_bytes, compare_dom};
pub use partial::{Partial, PartialId, PartialResponse, Swap, Trigger};
pub use rendered::{AlternateLink, Rendered, SeoData};
pub use template_auy_macros::view;
pub use third_party::{
    ExternalFrame, ExternalHtml, RenderPolicy, RenderRegistry, Sandbox, SandboxToken,
    ThirdPartyError, TrustedMarkup,
};
