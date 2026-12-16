//! Reexports nomeados para escrever uma view.

pub use crate::view;
pub use crate::{
    Action, AgentFragment, AgentStreamEvent, AlternateLink, Asset, AssetKey, AssetManifest,
    AssetMeta, AssetPlan, AssetPolicy, CacheClass, CachePlan, CancelAgentEffect, Component,
    ConfirmAgentEffect, ConfirmationDecision, ConfirmationId, ConfirmationOutcome,
    ConfirmationRequest, ConfirmationResult, Contrast, CspPlan, CsrfField, CsrfToken,
    ExternalFrame, ExternalHtml, Form, Method, Motion, Operation, OperationMeta, ParityMode,
    ParityOutcome, ParityReport, Partial, PartialId, PartialResponse, Path, Permission,
    RenderPolicy, RenderRegistry, Rendered, Sandbox, SandboxToken, SeoData, ServerFn, Sha256,
    SiteAssets, SlotMeta, SubmitKey, Swap, TextScale, Theme, ThirdPartyError, Trigger,
    TrustedMarkup, VaryKey, View, ViewConfig, compare_bytes, compare_dom, confirmation_form,
};
pub use html_auy::{
    Alt, AttrVal, Audio, Autocomplete, Class, Controls, ExternalUrl, Field, FieldName, FieldState,
    HeightPx, Href, Img, InputType, JsonForScript, Label, Lang, Loading, Markup, Msg, Picture,
    ProjectionKind, Render, SemanticNode, Source, Text, Track, Video, html,
};
