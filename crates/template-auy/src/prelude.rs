//! Reexports nomeados para escrever uma view.

pub use crate::view;
pub use crate::{
    Action, AgentFragment, AgentStreamEvent, AlternateLink, Asset, AssetKey, AssetManifest,
    AssetMeta, AssetPlan, AssetPolicy, AssetPosition, CacheClass, CachePlan, CancelAgentEffect,
    Component, ConfirmAgentEffect, ConfirmationDecision, ConfirmationId, ConfirmationOutcome,
    ConfirmationRequest, ConfirmationResult, CspPlan, CspSource, CsrfField, CsrfToken,
    ExternalFrame, ExternalHtml, Form, Method, Operation, OperationMeta, ParityMode, ParityOutcome,
    ParityReport, Partial, PartialId, PartialResponse, Path, Permission, RenderPolicy,
    RenderRegistry, Rendered, Sandbox, SandboxToken, SeoData, ServerFn, Sha256, SiteAssets,
    StrictPlan, SubmitKey, Swap, TemplatePage, TemplatePageError, ThirdPartyError, Trigger,
    TrustedMarkup, UploadMethod, VaryKey, View, compare_bytes, compare_dom, confirmation_form,
};
pub use html_auy::{
    Accept, Alt, AttrVal, Audio, Autocapitalize, Autocomplete, Autocorrect, Class, Controls,
    Decoding, EnterKeyHint, ExternalUrl, Field, FieldName, FieldState, HeightPx, Href, Id, Img,
    InputMode, InputType, Integrity, JsonForScript, LUrl, Label, Lang, Loading, Markup,
    MediaSource, Mime, Msg, Picture, ProjectionKind, Regions, Render, SemanticNode, ShellData,
    Source, Src, Text, Track, Video, WidthPx, html,
};
