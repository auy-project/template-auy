//! Todo `ProjectionKind` registrado projeta o mesmo nó semântico; novo kind falha aqui.

use html_auy::{ProjectionKind, SemanticNature, SemanticNode, SemanticNodeInput};

#[test]
fn every_projection_kind_has_a_projector() {
    let input = SemanticNodeInput::new(
        "resumo",
        "Resumo",
        SemanticNature::Text,
        "dois artigos",
        "pt-BR",
    );
    let node = SemanticNode::try_new(input);
    assert!(node.is_ok(), "nó semântico de amostra inválido");
    let Ok(node) = node else {
        return;
    };

    let mut names = Vec::new();
    for kind in ProjectionKind::ALL {
        assert!(
            node.project(kind).is_ok(),
            "kind '{}' sem projetor",
            kind.as_str()
        );
        assert_eq!(ProjectionKind::parse(kind.as_str()), Ok(kind));
        assert!(!names.contains(&kind.as_str()));
        names.push(kind.as_str());
    }
    assert_eq!(names.len(), ProjectionKind::ALL.len());
}
