use crate::MINI_CHECK;
use crate::MINI_TEST;
use crate::REGISTER_MINI_TEST;
use crate::mini_test::TestResult;

pub fn run_session_config_runtime_modification() -> TestResult {
    MINI_TEST!("Runtime Modification", {
        use crate::session_config::LAIKA_CONFIG;
        use crate::session_config::SessionConfig;

        LAIKA_CONFIG.write().reset();

        let mut config = SessionConfig::new();
        let other = SessionConfig::new();

        MINI_CHECK!(!config.explode_mesh_faces);
        MINI_CHECK!(config.scale_factor == 1.0);

        config.explode_mesh_faces = true;
        config.scale_factor = 0.001;

        MINI_CHECK!(config.explode_mesh_faces);
        MINI_CHECK!(config.scale_factor == 0.001);
        MINI_CHECK!(!other.explode_mesh_faces);
        MINI_CHECK!(other.scale_factor == 1.0);
        MINI_CHECK!(!LAIKA_CONFIG.read().explode_mesh_faces);
        MINI_CHECK!(LAIKA_CONFIG.read().scale_factor == 1.0);

        LAIKA_CONFIG.write().explode_mesh_faces = true;
        LAIKA_CONFIG.write().scale_factor = 0.001;

        MINI_CHECK!(LAIKA_CONFIG.read().explode_mesh_faces);
        MINI_CHECK!(LAIKA_CONFIG.read().scale_factor == 0.001);

        LAIKA_CONFIG.write().reset();

        MINI_CHECK!(!LAIKA_CONFIG.read().explode_mesh_faces);
        MINI_CHECK!(LAIKA_CONFIG.read().scale_factor == 1.0);

        config.reset();

        MINI_CHECK!(!config.explode_mesh_faces);
        MINI_CHECK!(config.scale_factor == 1.0);
    })
}

REGISTER_MINI_TEST!(
    "SessionConfig",
    "Runtime Modification",
    crate::session_config_test::run_session_config_runtime_modification
);
