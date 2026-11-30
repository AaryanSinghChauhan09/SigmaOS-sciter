//! SigmaOS sciter — Sciter embeddable HTML/CSS/JS UI engine
#![forbid(unsafe_code)]

/// Runtime capability model for the sciter component.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SciterRuntime {
    /// Primary interpreter/launcher present.
    pub runtime_present: bool,
    /// Detected language bindings/modules.
    pub bindings: Vec<String>,
}

impl SciterRuntime {
    /// Whether the runtime is usable.
    pub fn is_usable(&self) -> bool {
        self.runtime_present && !self.bindings.is_empty()
    }

    /// Environment exports for SigmaOS sessions.
    pub fn env_exports(&self) -> Vec<(String, String)> {
        let out = Vec::new();
        out
    }

    /// Render exports as KEY=VALUE lines.
    pub fn render_env(&self) -> String {
        self.env_exports()
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usable_requires_runtime_and_binding_aaa() {
        // Arrange
        let ok = SciterRuntime {
            runtime_present: true,
            bindings: vec!["x".into()],
        };
        let no_rt = SciterRuntime {
            runtime_present: false,
            bindings: vec!["x".into()],
        };
        // Act & Assert
        assert!(ok.is_usable());
        assert!(!no_rt.is_usable());
    }

    #[test]
    fn test_no_bindings_not_usable_aaa() {
        // Arrange
        let rt = SciterRuntime {
            runtime_present: true,
            bindings: vec![],
        };
        // Act & Assert
        assert!(!rt.is_usable());
    }

    #[test]
    fn test_render_env_format_aaa() {
        // Arrange
        let rt = SciterRuntime::default();
        // Act
        let out = rt.render_env();
        // Assert
        for line in out.lines() {
            assert!(line.contains('='));
        }
    }

    #[test]
    fn test_render_env_empty() {
        // Arrange
        let rt = SciterRuntime::default();

        // Act
        let out = rt.render_env();

        // Assert
        assert!(out.is_empty());
    }

    #[test]
    fn test_runtime_present_false() {
        // Arrange
        let rt = SciterRuntime {
            runtime_present: false,
            bindings: vec!["sciter".into()],
        };

        // Act & Assert
        assert!(!rt.is_usable());
    }

    #[test]
    fn test_multiple_bindings() {
        // Arrange
        let rt = SciterRuntime {
            runtime_present: true,
            bindings: vec!["sciter".into(), "sciter.js".into()],
        };

        // Act & Assert
        assert!(rt.is_usable());
        assert_eq!(rt.bindings.len(), 2);
    }

    #[test]
    fn test_default_runtime() {
        // Arrange / Act
        let rt = SciterRuntime::default();

        // Assert
        assert!(!rt.runtime_present);
        assert!(rt.bindings.is_empty());
    }
}
