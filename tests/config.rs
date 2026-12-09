use ub33n5erved::{Config, ConfigError};

#[test]
fn parses_and_round_trips_the_example_configuration() {
    let source = include_str!("../config.example.toml");
    let config = Config::from_toml(source).unwrap();
    let serialized = config.to_toml().unwrap();
    let reparsed = Config::from_toml(&serialized).unwrap();

    assert_eq!(config, reparsed);
    assert_eq!(config.smb.port, 445);
    assert_eq!(config.smb.credentials.password_env, "SMB_PASSWORD");
}

#[test]
fn rejects_unknown_fields_including_inline_passwords() {
    let source = r#"
        [merino]
        host = "merino.example.invalid"
        port = 7443

        [smb]
        host = "fileserver.example.invalid"
        port = 445
        share = "docs"
        password = "must-not-be-in-config"

        [smb.credentials]
        username = "operator"
        password_env = "SMB_PASSWORD"
    "#;

    assert!(matches!(
        Config::from_toml(source),
        Err(ConfigError::Toml(_))
    ));
}

#[test]
fn rejects_zero_ports() {
    let source = r#"
        [merino]
        host = "merino.example.invalid"
        port = 7443

        [smb]
        host = "fileserver.example.invalid"
        port = 0
        share = "../private"

        [smb.credentials]
        username = "operator"
        password_env = "SMB_PASSWORD"
    "#;

    assert!(matches!(
        Config::from_toml(source),
        Err(ConfigError::InvalidField("smb.port", _))
    ));
}

#[test]
fn rejects_share_paths() {
    let source = r#"
        [merino]
        host = "merino.example.invalid"
        port = 7443

        [smb]
        host = "fileserver.example.invalid"
        port = 445
        share = "../private"

        [smb.credentials]
        username = "operator"
        password_env = "SMB_PASSWORD"
    "#;

    assert!(matches!(
        Config::from_toml(source),
        Err(ConfigError::InvalidField("smb.share", _))
    ));
}

#[test]
fn rejects_invalid_credential_environment_variable_names() {
    let source = r#"
        [merino]
        host = "merino.example.invalid"
        port = 7443

        [smb]
        host = "fileserver.example.invalid"
        port = 445
        share = "docs"

        [smb.credentials]
        username = "operator"
        password_env = "SMB-PASSWORD"
    "#;

    assert!(matches!(
        Config::from_toml(source),
        Err(ConfigError::InvalidField("smb.credentials.password_env", _))
    ));
}
