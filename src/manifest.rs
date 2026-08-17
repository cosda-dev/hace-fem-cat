// CAT Manifests - predefined contracts for Brain commands

use super::{Cat, CatHeader, CatIntent, CatStatus, Presentation, InputSpec, OutputSpec, 
           AuthorityLevel, ExecutionSpec, TransportSpec, RendererHints, FieldSpec};

/// Predefined CAT manifests for common commands

pub fn brain_prompt() -> Cat {
    Cat {
        header: CatHeader {
            id: "CAT://brain.prompt.v1".to_string(),
            intent: CatIntent::Execute,
            status: CatStatus::Active,
            locale: Some("vi-85".to_string()),
        },
        namespace: "brain".to_string(),
        command: "prompt".to_string(),
        presentation: Presentation {
            title: "Brain Prompt".to_string(),
            description: "Execute prompt through Brain model".to_string(),
        },
        input: InputSpec {
            prompt: Some(FieldSpec {
                field_type: "string".to_string(),
                required: true,
            }),
            ..Default::default()
        },
        output: OutputSpec {
            result: Some(FieldSpec {
                field_type: "tokens".to_string(),
                required: true,
            }),
            ..Default::default()
        },
        authority: AuthorityLevel::Public,
        execution: ExecutionSpec {
            cli: "hace brain prompt".to_string(),
            transport: TransportSpec {
                serialize: true,
                compress: false,
                encrypt: false,
                split: false,
            },
        },
        renderer: RendererHints {
            cli: true,
            html: true,
            avs: true,
            chat: true,
            cri: false,
        },
    }
}

pub fn brain_model_verify() -> Cat {
    Cat {
        header: CatHeader {
            id: "CAT://brain.model.verify.v1".to_string(),
            intent: CatIntent::Verify,
            status: CatStatus::Active,
            locale: None,
        },
        namespace: "brain".to_string(),
        command: "model.verify".to_string(),
        presentation: Presentation {
            title: "Verify Model".to_string(),
            description: "Verify GGUF model integrity".to_string(),
        },
        input: InputSpec {
            model_path: Some(FieldSpec {
                field_type: "path".to_string(),
                required: true,
            }),
            ..Default::default()
        },
        output: OutputSpec {
            report: Some(FieldSpec {
                field_type: "verification".to_string(),
                required: true,
            }),
            ..Default::default()
        },
        authority: AuthorityLevel::Trusted,
        execution: ExecutionSpec {
            cli: "hace brain model verify".to_string(),
            ..Default::default()
        },
        renderer: RendererHints {
            cli: true,
            ..Default::default()
        },
    }
}

pub fn brain_replay_run() -> Cat {
    Cat {
        header: CatHeader {
            id: "CAT://brain.replay.run.v1".to_string(),
            intent: CatIntent::Replay,
            status: CatStatus::Active,
            locale: None,
        },
        namespace: "brain".to_string(),
        command: "replay.run".to_string(),
        presentation: Presentation {
            title: "Replay Session".to_string(),
            description: "Replay brain session from file".to_string(),
        },
        input: InputSpec {
            path: Some(FieldSpec {
                field_type: "path".to_string(),
                required: true,
            }),
            ..Default::default()
        },
        output: OutputSpec {
            result: Some(FieldSpec {
                field_type: "tokens".to_string(),
                required: true,
            }),
            ..Default::default()
        },
        authority: AuthorityLevel::Public,
        execution: ExecutionSpec {
            cli: "hace brain replay run".to_string(),
            ..Default::default()
        },
        renderer: RendererHints {
            cli: true,
            ..Default::default()
        },
    }
}