//! View de agente: parciais nomeados, confirmação e recibo.

use html_auy::{Action, CsrfToken, LUrl, Text};
use template_auy::{
    AgentFragment, AgentStreamEvent, CancelAgentEffect, ConfirmAgentEffect, ConfirmationDecision,
    ConfirmationId, ConfirmationOutcome, ConfirmationRequest, ConfirmationResult, Operation,
    PartialId, ServerFn, confirmation_form,
};

struct Confirm;

impl ServerFn<ConfirmationRequest, ConfirmationResult> for Confirm {
    type Error = &'static str;

    fn call(input: ConfirmationRequest) -> Result<ConfirmationResult, Self::Error> {
        let outcome = match input.decision() {
            ConfirmationDecision::Accept => ConfirmationOutcome::Applied,
            ConfirmationDecision::Reject => ConfirmationOutcome::Rejected,
        };
        Ok(ConfirmationResult::new(
            input.confirmation_id().clone(),
            outcome,
        ))
    }
}

#[test]
fn agent_partials_are_named_and_distinct() {
    let all = [
        PartialId::AGENT_TRANSCRIPT,
        PartialId::AGENT_TOOL_CARD,
        PartialId::AGENT_CONFIRMATION,
        PartialId::AGENT_CITATION,
        PartialId::AGENT_RECEIPT,
    ];
    for (index, id) in all.iter().enumerate() {
        assert!(id.as_str().starts_with("agent."));
        for other in &all[index + 1..] {
            assert_ne!(id, other);
        }
    }
}

#[test]
fn stream_events_map_to_one_partial_each() {
    assert_eq!(AgentStreamEvent::Text.fragment(), AgentFragment::Transcript);
    assert_eq!(AgentStreamEvent::Tool.fragment(), AgentFragment::ToolCard);
    assert_eq!(
        AgentStreamEvent::InterruptRequested.fragment(),
        AgentFragment::Confirmation
    );
    assert_eq!(
        AgentStreamEvent::RunFinished.fragment(),
        AgentFragment::Receipt
    );
    assert_eq!(
        AgentStreamEvent::InterruptRequested.fragment().partial_id(),
        PartialId::AGENT_CONFIRMATION
    );
}

#[test]
fn confirmation_id_is_opaque_and_validated() {
    assert!(ConfirmationId::try_new("").is_none());
    assert!(ConfirmationId::try_new("com espaço").is_none());
    assert!(ConfirmationId::try_new("x".repeat(65)).is_none());
    let id = ConfirmationId::try_new("run-1:confirm_2").expect("id");
    assert_eq!(id.as_str(), "run-1:confirm_2");
}

#[test]
fn confirmation_form_has_csrf_two_choices_and_escaped_labels() {
    let action = Action::new(LUrl::new("/agent/confirm").expect("url"));
    let csrf = CsrfToken::new("tok").expect("csrf");
    let id = ConfirmationId::try_new("conf-1").expect("id");
    let markup = confirmation_form(
        &action,
        csrf,
        &id,
        Text::new("<aceitar>"),
        Text::new("<recusar>"),
    );
    assert!(markup.as_str().contains("name=\"_token\""));
    assert!(markup.as_str().contains("name=\"confirmation_id\""));
    assert!(markup.as_str().contains("value=\"conf-1\""));
    assert!(markup.as_str().contains("value=\"accept\""));
    assert!(markup.as_str().contains("value=\"reject\""));
    assert!(markup.as_str().contains("&lt;aceitar&gt;"));
    assert!(markup.as_str().contains("&lt;recusar&gt;"));
    assert!(!markup.as_str().contains("<aceitar>"));
}

#[test]
fn server_fn_returns_receipt_without_granting_authority() {
    let id = ConfirmationId::try_new("conf-1").expect("id");
    let request = ConfirmationRequest::new(id, ConfirmationDecision::Accept);
    let result = Confirm::call(request).expect("recibo");
    assert_eq!(result.outcome(), ConfirmationOutcome::Applied);
    assert_eq!(result.confirmation_id().as_str(), "conf-1");
}

#[test]
fn operations_are_named_in_the_registry() {
    assert_eq!(ConfirmAgentEffect.id(), "confirm-agent-effect");
    assert_eq!(CancelAgentEffect.id(), "cancel-agent-effect");
}
